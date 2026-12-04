//! Elapsed time as the work clock shows it.

/// `mm:ss`, both padded to two digits; past 59:59 the minutes go on (`60:00`, `100:00`), as the
/// accepted clock (R5 roll-clock 2) shows.
pub fn format(elapsed_s: u64) -> String {
    format!("{:02}:{:02}", elapsed_s / 60, elapsed_s % 60)
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn mmss_formats() {
        assert_eq!(format(0), "00:00");
        assert_eq!(format(10), "00:10");
        assert_eq!(format(599), "09:59");
        assert_eq!(format(600), "10:00");
        assert_eq!(format(3599), "59:59");
        // R5 roll-clock 2 (accepted): past 59:59 the minutes keep counting.
        assert_eq!(format(3600), "60:00");
        assert_eq!(format(3660), "61:00");
        assert_eq!(format(6000), "100:00");
    }
}
