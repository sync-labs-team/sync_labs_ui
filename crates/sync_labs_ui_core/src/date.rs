//! Civil calendar and 24-hour clock without time zones or the system clock.
/// Validated Gregorian day in years 1 through 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate {
    year: u16,
    month: u8,
    day: u8,
}
impl CivilDate {
    /// Check year, month and day.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let max = Self::days_in_month(year, month)?;
        (day > 0 && day <= max).then_some(Self { year, month, day })
    }
    /// Year.
    pub fn year(self) -> u16 {
        self.year
    }
    /// Month (1-12).
    pub fn month(self) -> u8 {
        self.month
    }
    /// Day (1-31).
    pub fn day(self) -> u8 {
        self.day
    }
    /// Gregorian month length.
    pub fn days_in_month(year: u16, month: u8) -> Option<u8> {
        if !(1..=9999).contains(&year) {
            return None;
        }
        Some(match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if year.is_multiple_of(400)
                || year.is_multiple_of(4) && !year.is_multiple_of(100) =>
            {
                29
            }
            2 => 28,
            _ => return None,
        })
    }
    /// First day of adjacent month; none at year boundaries.
    pub fn next_month(self, forward: bool) -> Option<Self> {
        match (forward, self.month) {
            (true, 12) => Self::new(self.year.checked_add(1)?, 1, 1),
            (false, 1) => Self::new(self.year.checked_sub(1)?, 12, 1),
            (true, m) => Self::new(self.year, m + 1, 1),
            (false, m) => Self::new(self.year, m - 1, 1),
        }
    }
    /// Monday=0 through Sunday=6 in the Gregorian calendar.
    pub fn weekday(self) -> u8 {
        let years = u32::from(self.year) - 1;
        let prior_months: u32 = (1..self.month)
            .map(|m| u32::from(Self::days_in_month(self.year, m).unwrap()))
            .sum();
        ((years * 365 + years / 4 - years / 100 + years / 400 + prior_months + u32::from(self.day)
            - 1)
            % 7) as u8
    }
    /// Parse exactly DD/MM/YYYY and validate Gregorian bounds.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('/');
        let d = parts.next()?;
        let m = parts.next()?;
        let y = parts.next()?;
        if parts.next().is_some()
            || d.len() != 2
            || m.len() != 2
            || y.len() != 4
            || !d
                .bytes()
                .chain(m.bytes())
                .chain(y.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return None;
        }
        Self::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    }
    /// Date displayed as DD/MM/YYYY.
    pub fn display(self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }
}
/// Validated 24-hour time with minute precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilTime {
    hour: u8,
    minute: u8,
}
impl CivilTime {
    /// Hours 0-23 and minutes 0-59.
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }
    /// Hour.
    pub fn hour(self) -> u8 {
        self.hour
    }
    /// Minute.
    pub fn minute(self) -> u8 {
        self.minute
    }
    /// Parse exactly HH:MM.
    pub fn parse(s: &str) -> Option<Self> {
        let (h, m) = s.split_once(':')?;
        if h.len() != 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        Self::new(h.parse().ok()?, m.parse().ok()?)
    }
    /// Add signed minutes, clamped to the same civil day.
    pub fn step_minutes(self, delta: i16) -> Self {
        let total =
            (i32::from(self.hour) * 60 + i32::from(self.minute) + i32::from(delta)).clamp(0, 1439);
        Self::new((total / 60) as u8, (total % 60) as u8).unwrap()
    }
    /// Display HH:MM.
    pub fn display(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}
