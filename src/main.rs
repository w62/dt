use calamine::{Data, DataType, Reader, Xlsx, open_workbook}; // FIX: Import Data enum instead of DataType trait
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use tera::{Context, Tera};

#[derive(Serialize, Debug)]
struct RouterConfig {
    hostname: String,
    vlan_id: u32,
    vlan_desc: String,
    wan_ip: String,
    wan_mask: String,
    next_hop: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tera = match Tera::new("templates/**/*") {
        Ok(t) => t,
        Err(e) => {
            println!("Template parsing error(s): {}", e);
            ::std::process::exit(1);
        }
    };

    let mut workbook: Xlsx<_> = open_workbook("routers.xlsx")?;

    // Fix applied from previous step
    if let Ok(range) = workbook.worksheet_range("Sheet1") {
        let mut rows = range.rows();
        let _header = rows.next();

        for row in rows {
            let hostname = row[0].get_string().unwrap_or("Unknown").to_string();

            // FIX: Match on Data enum variants, not the DataType trait
            let vlan_id = match &row[1] {
                Data::Float(f) => *f as u32,
                Data::Int(i) => *i as u32,
                _ => 1,
            };

            let vlan_desc = row[2].get_string().unwrap_or("").to_string();
            let wan_ip = row[3].get_string().unwrap_or("").to_string();
            let wan_mask = row[4].get_string().unwrap_or("").to_string();
            let next_hop = row[5].get_string().unwrap_or("").to_string();

            if hostname == "Unknown" || wan_ip.is_empty() {
                continue;
            }

            let mut context = Context::new();
            context.insert("hostname", &hostname);
            context.insert("vlan_id", &vlan_id);
            context.insert("vlan_desc", &vlan_desc);
            context.insert("wan_ip", &wan_ip);
            context.insert("wan_mask", &wan_mask);
            context.insert("next_hop", &next_hop);

            let rendered_config = tera.render("huawei.j2", &context)?;

            let file_name = format!("output_{}.cfg", hostname);
            let mut file = File::create(&file_name)?;
            file.write_all(rendered_config.as_bytes())?;

            println!("Successfully generated: {}", file_name);
        }
    } else {
        eprintln!("Error: Sheet1 not found or unreadable inside routers.xlsx");
    }

    Ok(())
}

use std::net::Ipv4Addr;

/// Generates an IS-IS/CLNS System ID string from an IPv4 address,
/// framed with a custom Area Prefix ("10.") and Suffix (".10").
fn ipv4_to_clns_system_id(ip: Ipv4Addr) -> String {
    let octets = ip.octets();

    // 1. Format each octet to be exactly 3 digits long with leading zeros
    let padded_str = format!(
        "{:03}{:03}{:03}{:03}",
        octets[0], octets[1], octets[2], octets[3]
    );

    // 2. Break the 12-character padded string into three 4-digit blocks
    let block1 = &padded_str[0..4];
    let block2 = &padded_str[4..8];
    let block3 = &padded_str[8..12];

    // 3. Assemble with your specified "10" area prefix and "10" selector suffix
    format!("10.{}.{}.{}.10", block1, block2, block3)
}

fn ipv4_to_clns_system_id_2(ip: Ipv4Addr) -> String {
    let octets = ip.octets();

    // 1. Pad each octet to exactly 3 digits.
    // "192.168.10.1" becomes the 12-character string "192168010001"
    let padded_str = format!(
        "{:03}{:03}{:03}{:03}",
        octets[0], octets[1], octets[2], octets[3]
    );

    // 2. Convert to a Vector of chars to safely slice without indexing bugs
    let chars: Vec<char> = padded_str.chars().collect();

    // 3. Extract the 4-digit blocks manually
    // Block 1: chars 0 to 3  -> "1921"
    // Block 2: chars 4 to 7  -> "6801"
    // Block 3: chars 8 to 11 -> "0001"
    let block1: String = chars[0..4].iter().collect();
    let block2: String = chars[4..8].iter().collect();
    let block3: String = chars[8..12].iter().collect();

    // 4. Assemble the final NET string with the "10." area and ".10" selector
    format!("10.{}.{}.{}.10", block1, block2, block3)
}
