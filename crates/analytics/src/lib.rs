//! Dataset-independent accounting summaries. Polars ingestion follows dataset selection.
use petfinder_core::{FundingBreakdown, FundingError};

pub fn total_net_minor(rows: &[FundingBreakdown]) -> Result<i64, FundingError> {
    rows.iter().try_fold(0i64, |total, row| {
        total
            .checked_add(row.net_minor()?)
            .ok_or(FundingError::AmountOutOfRange)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_positive_and_negative_rows_without_wrapping() {
        let rows = [
            FundingBreakdown {
                revenue_minor: 100,
                ..Default::default()
            },
            FundingBreakdown {
                operating_costs_minor: 150,
                ..Default::default()
            },
        ];
        assert_eq!(total_net_minor(&rows), Ok(-50));
        assert_eq!(total_net_minor(&[]), Ok(0));
        assert!(
            total_net_minor(
                &[FundingBreakdown {
                    revenue_minor: i64::MAX as u64,
                    ..Default::default()
                }; 2]
            )
            .is_err()
        );
    }
}
