use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfidenceFlag {
    BAD,
    GOOD,
    UNKNOWN,
}

impl ConfidenceFlag {
    pub fn as_bool(self) -> Option<bool> {
        match self {
            ConfidenceFlag::BAD => Some(false),
            ConfidenceFlag::GOOD => Some(true),
            ConfidenceFlag::UNKNOWN => None,
        }
    }
}

impl TryFrom<u8> for ConfidenceFlag {
    type Error = u8;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            b'0' => Ok(ConfidenceFlag::BAD),
            b'1' => Ok(ConfidenceFlag::GOOD),
            b'X' => Ok(ConfidenceFlag::UNKNOWN),
            _ => Err(byte),
        }
    }
}

pub trait ConfidenceLevel: FromStr {
    fn flags(&self) -> Vec<ConfidenceFlag>;

    fn all_good(&self) -> bool {
        self.flags()
            .iter()
            .all(|flag| *flag == ConfidenceFlag::GOOD)
    }
}

pub fn parse_flags<const N: usize>(raw: &str) -> Option<[ConfidenceFlag; N]> {
    raw.as_bytes()
        .iter()
        .map(|&byte| ConfidenceFlag::try_from(byte).ok())
        .collect::<Option<Vec<ConfidenceFlag>>>()?
        .try_into()
        .ok()
}

#[cfg(test)]
mod test;
