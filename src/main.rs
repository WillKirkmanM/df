use sysinfo::Disks;

fn main() {
    // 1. Initialise the Disks struct and refresh the list to get current data
    let disks = Disks::new_with_refreshed_list();

    // 2. Print the Header with specific spacing
    // < align left, > align right
    println!(
        "{:<15} {:>10} {:>10} {:>10} {:>6} {:<20}",
        "Filesystem", "Size", "Used", "Avail", "Use%", "Mounted on"
    );

    // 3. Iterate over the detected disks
    for disk in &disks {
        let total_space = disk.total_space();
        let available_space = disk.available_space();
        let used_space = total_space - available_space;

        // Calculate usage percentage (handle division by zero)
        let usage_percent = if total_space > 0 {
            (used_space as f64 / total_space as f64) * 100.0
        } else {
            0.0
        };

        // 4. Print the row
        println!(
            "{:<15} {:>10} {:>10} {:>10} {:>5.0}% {:<20}",
            truncate(disk.name().to_str().unwrap_or("-"), 15), // Filesystem name
            bytes_to_human(total_space),                        // Size
            bytes_to_human(used_space),                         // Used
            bytes_to_human(available_space),                    // Avail
            usage_percent,                                      // Use%
            disk.mount_point().to_string_lossy()                // Mounted on
        );
    }
}

/// Helper function to convert raw bytes to human-readable string (KB, MB, GB)
fn bytes_to_human(bytes: u64) -> String {
    const UNIT: u64 = 1024;
    if bytes < UNIT {
        return format!("{} B", bytes);
    }
    let exp = (bytes as f64).ln() / (UNIT as f64).ln();
    let prefix = "KMGTPE"
        .chars()
        .nth(exp as usize - 1)
        .unwrap_or('?');
    
    let value = bytes as f64 / UNIT.pow(exp as u32) as f64;
    format!("{:.1}{}", value, prefix)
}

/// Helper to truncate long names for cleaner table output
fn truncate(s: &str, max_width: usize) -> String {
    if s.len() > max_width {
        format!("{}..", &s[..max_width - 2])
    } else {
        s.to_string()
    }
}