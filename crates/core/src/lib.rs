//! Shared domain contracts. Amounts are integer minor units in one currency.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FundingBreakdown {
    pub revenue_minor: u64,
    pub refunds_minor: u64,
    pub payment_fees_minor: u64,
    pub operating_costs_minor: u64,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FundingError {
    #[error("the amount exceeds the supported accounting range")]
    AmountOutOfRange,
}

impl FundingBreakdown {
    /// Returns a signed balance, preserving losses instead of clamping them to zero.
    pub fn net_minor(&self) -> Result<i64, FundingError> {
        let net = i128::from(self.revenue_minor)
            - i128::from(self.refunds_minor)
            - i128::from(self.payment_fees_minor)
            - i128::from(self.operating_costs_minor);
        i64::try_from(net).map_err(|_| FundingError::AmountOutOfRange)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoundationStatus {
    pub project: String,
    pub version: String,
    pub database_configured: bool,
    pub model_loaded: bool,
    pub payments: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtracts_all_costs_and_preserves_losses() {
        let balance = FundingBreakdown {
            revenue_minor: 10_000,
            refunds_minor: 1_000,
            payment_fees_minor: 300,
            operating_costs_minor: 500,
        };
        assert_eq!(balance.net_minor(), Ok(8_200));
        assert_eq!(
            FundingBreakdown {
                revenue_minor: 0,
                ..balance
            }
            .net_minor(),
            Ok(-1_800)
        );
    }

    #[test]
    fn rejects_values_outside_the_accounting_range() {
        assert_eq!(
            FundingBreakdown {
                revenue_minor: u64::MAX,
                ..Default::default()
            }
            .net_minor(),
            Err(FundingError::AmountOutOfRange)
        );
        assert_eq!(
            FundingBreakdown {
                refunds_minor: u64::MAX,
                ..Default::default()
            }
            .net_minor(),
            Err(FundingError::AmountOutOfRange)
        );
    }
}
