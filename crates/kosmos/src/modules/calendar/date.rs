//! Aritmetica di calendario pura (gregoriano, settimana da lunedì): niente orologio, niente dipendenze.

/// Minuti in un giorno.
pub const DAY_MIN: i32 = 24 * 60;

/// Data del calendario gregoriano. L'ordine dei campi dà l'ordine cronologico.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalDate {
    pub y: i32,
    pub m: u8,
    pub d: u8,
}

pub fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u8) -> u8 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl CalDate {
    pub const fn new(y: i32, m: u8, d: u8) -> Self {
        Self { y, m, d }
    }

    /// Giorni dal 1970-01-01 (algoritmo `days_from_civil`).
    pub fn to_days(self) -> i64 {
        let y = i64::from(self.y) - i64::from(self.m <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (i64::from(self.m) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.d) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(z: i64) -> Self {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let y = (yoe + era * 400) as i32 + i32::from(m <= 2);
        Self { y, m, d }
    }

    /// Oggi secondo l'orologio di sistema, in UTC (per il giorno locale l'app passa la sua data).
    pub fn today() -> Self {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Self::from_days((secs / 86_400) as i64)
    }

    pub fn add_days(self, n: i64) -> Self {
        Self::from_days(self.to_days() + n)
    }

    /// 0 = lunedì … 6 = domenica.
    pub fn weekday(self) -> u8 {
        (self.to_days() + 3).rem_euclid(7) as u8
    }

    pub fn is_weekend(self) -> bool {
        self.weekday() >= 5
    }

    /// Il lunedì della settimana che contiene la data.
    pub fn week_start(self) -> Self {
        self.add_days(-i64::from(self.weekday()))
    }

    pub fn month_start(self) -> Self {
        Self { d: 1, ..self }
    }

    /// Somma `n` mesi tenendo il giorno, ridotto all'ultimo del mese se non esiste (31 gen + 1 → 28/29 feb).
    pub fn add_months(self, n: i32) -> Self {
        let t = self.y * 12 + i32::from(self.m) - 1 + n;
        let (y, m) = (t.div_euclid(12), (t.rem_euclid(12) + 1) as u8);
        Self { y, m, d: self.d.min(days_in_month(y, m)) }
    }

    /// Numero di settimana ISO 8601.
    pub fn iso_week(self) -> u8 {
        let thursday = self.add_days(3 - i64::from(self.weekday()));
        let jan1 = Self::new(thursday.y, 1, 1);
        ((thursday.to_days() - jan1.to_days()) / 7 + 1) as u8
    }
}

/// Istante: data e minuti dalla mezzanotte (0..=1440, 1440 = fine giorno).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalMoment {
    pub date: CalDate,
    pub minute: i32,
}

impl CalMoment {
    pub const fn new(date: CalDate, minute: i32) -> Self {
        Self { date, minute }
    }

    /// Minuti dal 1970-01-01: l'ordine e le differenze fra istanti passano da qui.
    pub fn total(self) -> i64 {
        self.date.to_days() * i64::from(DAY_MIN) + i64::from(self.minute)
    }

    pub fn from_total(t: i64) -> Self {
        let day = t.div_euclid(i64::from(DAY_MIN));
        Self { date: CalDate::from_days(day), minute: t.rem_euclid(i64::from(DAY_MIN)) as i32 }
    }

    pub fn shifted(self, minutes: i64) -> Self {
        Self::from_total(self.total() + minutes)
    }
}

/// Intervallo `[start, end)`. Per un evento «tutto il giorno» contano solo le date (estremi inclusi).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalRange {
    pub start: CalMoment,
    pub end: CalMoment,
}

impl CalRange {
    pub const fn new(start: CalMoment, end: CalMoment) -> Self {
        Self { start, end }
    }

    pub fn on_day(date: CalDate, from: i32, to: i32) -> Self {
        Self::new(CalMoment::new(date, from), CalMoment::new(date, to))
    }

    pub fn minutes(&self) -> i64 {
        self.end.total() - self.start.total()
    }

    /// Il giorno `d` è toccato dall'intervallo (per `all_day`, estremi inclusi; per gli altri la fine esclusa a mezzanotte).
    pub fn touches_day(&self, d: CalDate, all_day: bool) -> bool {
        if all_day {
            return self.start.date <= d && d <= self.end.date;
        }
        let last = if self.end.minute == 0 && self.end.date > self.start.date { self.end.date.add_days(-1) } else { self.end.date };
        self.start.date <= d && d <= last
    }
}
