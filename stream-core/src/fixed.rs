use std::{fmt, ops::{Add, Sub, Mul, Div}, str::FromStr};

/// Simple 1e8 fixed-point decimal for prices/sizes (like sats precision).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fp(pub i128);

const SCALE: i128 = 100_000_000;

impl Fp {
    pub fn zero() -> Self { Fp(0) }
    pub fn from_i64(x: i64) -> Self { Fp((x as i128) * SCALE) }
    pub fn as_f64(self) -> f64 { (self.0 as f64) / (SCALE as f64) }
    pub fn to_string(self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let mut n = self.0.abs();
        let int = n / SCALE;
        let frac = n % SCALE;
        format!("{}{}.{:08}", sign, int, frac)
            .trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl FromStr for Fp {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() { return Ok(Fp::zero()); }
        let neg = s.starts_with('-');
        let s = s.strip_prefix('-').unwrap_or(s);
        let parts: Vec<&str> = s.split('.').collect();
        let int: i128 = parts.get(0).unwrap_or(&"0").parse().unwrap_or(0);
        let frac_str = parts.get(1).copied().unwrap_or(""); 
        let mut frac_scaled: i128 = 0;
        if !frac_str.is_empty() {
            let mut f = frac_str.to_string();
            if f.len() > 8 { f.truncate(8); }
            while f.len() < 8 { f.push('0'); }
            frac_scaled = f.parse::<i128>().unwrap_or(0);
        }
        let mut v = int * SCALE + frac_scaled;
        if neg { v = -v; }
        Ok(Fp(v))
    }
}

impl fmt::Debug for Fp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
impl fmt::Display for Fp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl Add for Fp {
    type Output = Fp;
    fn add(self, rhs: Fp) -> Fp { Fp(self.0 + rhs.0) }
}
impl Sub for Fp {
    type Output = Fp;
    fn sub(self, rhs: Fp) -> Fp { Fp(self.0 - rhs.0) }
}
impl Mul for Fp {
    type Output = Fp;
    fn mul(self, rhs: Fp) -> Fp { Fp((self.0 * rhs.0) / SCALE) }
}
impl Div for Fp {
    type Output = Fp;
    fn div(self, rhs: Fp) -> Fp { Fp((self.0 * SCALE) / rhs.0) }
}
