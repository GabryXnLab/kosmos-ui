use crate::plot::localize;

/// [`format_number_in`] col punto decimale.
pub fn format_number(value: f64, decimals: usize, unit: Option<&str>) -> String {
    format_number_in(value, decimals, unit, '.')
}

/// Formatta un numero per una cella. Separatore decimale `decimal` (`Labels.decimal`); notazione scientifica oltre 1e9
/// o sotto 1e-4 (valore diverso da zero); NaN e infiniti sono ignoti («—»); un risultato arrotondato a zero non porta segno.
pub fn format_number_in(value: f64, decimals: usize, unit: Option<&str>, decimal: char) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    let a = value.abs();
    let mut s = if value != 0.0 && !(1e-4..=1e9).contains(&a) {
        format!("{value:.decimals$e}")
    } else {
        format!("{value:.decimals$}")
    };
    if s.starts_with('-') && !s.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        s.remove(0);
    }
    s = localize(s, decimal);
    if let Some(u) = unit.filter(|u| !u.is_empty()) {
        s.push(' ');
        s.push_str(u);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::{format_number as f, format_number_in};

    #[test]
    fn fixed_decimals() {
        assert_eq!(f(1.23456, 2, None), "1.23");
        assert_eq!(f(42.0, 0, None), "42");
        assert_eq!(f(1234567.5, 1, None), "1234567.5");
    }

    #[test]
    fn negative_zero_loses_sign() {
        assert_eq!(f(-0.0, 2, None), "0.00");
        assert_eq!(f(-0.0001, 2, None), "0.00");
        assert_eq!(f(-0.0, 0, None), "0");
    }

    #[test]
    fn negative_keeps_sign() {
        assert_eq!(f(-2.5, 1, None), "-2.5");
    }

    #[test]
    fn scientific_above_1e9() {
        assert_eq!(f(1.5e10, 2, None), "1.50e10");
        assert_eq!(f(-2e12, 1, None), "-2.0e12");
        assert_eq!(f(1e9, 0, None), "1000000000");
    }

    #[test]
    fn scientific_below_1e_minus_4() {
        assert_eq!(f(2.5e-6, 1, None), "2.5e-6");
        assert_eq!(f(1e-4, 4, None), "0.0001");
    }

    #[test]
    fn exact_zero_is_never_scientific() {
        assert_eq!(f(0.0, 3, None), "0.000");
    }

    #[test]
    fn non_finite_is_unknown() {
        assert_eq!(f(f64::NAN, 2, None), "—");
        assert_eq!(f(f64::INFINITY, 2, Some("m")), "—");
        assert_eq!(f(f64::NEG_INFINITY, 0, None), "—");
    }

    #[test]
    fn decimal_separator_follows_the_language_but_not_the_unit() {
        let (it, en) = (crate::Labels::italian().decimal, crate::Labels::english().decimal);
        assert_eq!(format_number_in(9.81, 2, Some("m.s"), it), "9,81 m.s");
        assert_eq!(format_number_in(9.81, 2, Some("m.s"), en), "9.81 m.s");
        assert_eq!(format_number_in(2.5e-6, 1, None, it), "2,5e-6");
        assert_eq!(format_number_in(-0.0001, 2, None, it), "0,00");
    }

    #[test]
    fn unit_is_appended() {
        assert_eq!(f(9.81, 2, Some("m/s²")), "9.81 m/s²");
        assert_eq!(f(1.0, 0, Some("")), "1");
    }
}
