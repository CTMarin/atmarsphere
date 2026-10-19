use std::{str::FromStr, vec};

use crate::model::{
    AtmarsphereError,
    confidence::{ConfidenceFlag, ConfidenceLevel, parse_flags},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressureConfidence {
    pub oscillator: ConfidenceFlag,
    pub shadow_effect: ConfidenceFlag,
}

impl FromStr for PressureConfidence {
    type Err = AtmarsphereError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [oscillator, shadow_effect] = parse_flags::<2>(s)
            .ok_or_else(|| AtmarsphereError::InvalidConfidenceLevel(s.to_string()))?;
        Ok(Self {
            oscillator,
            shadow_effect,
        })
    }
}

impl ConfidenceLevel for PressureConfidence {
    fn flags(&self) -> Vec<ConfidenceFlag> {
        vec![self.oscillator, self.shadow_effect]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressureReading {
    pub value_pa: Option<f64>,
    pub uncertainty_pa: Option<f64>,
    pub confidence: Option<PressureConfidence>,
}

#[cfg(test)]
mod test;
