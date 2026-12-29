//! Cost of the last seven full days by product, from the organization's analytics.
//!
//! Requires ANTHROPIC_ADMIN_KEY for the report, and ANTHROPIC_API_KEY because
//! `Client::from_env` reads it. Only reads data.

use futures::StreamExt;
use threatflux_anthropic_sdk::{
    models::organization::{
        AnalyticsBucketWidth, AnalyticsCostReportGroupBy, AnalyticsCostReportListParams,
    },
    Client, PaginationLimits, Timestamp,
};

const DAY: i64 = 24 * 60 * 60;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let now = Timestamp::now().as_second();
    let today = now - now % DAY;

    let params = AnalyticsCostReportListParams::new(Timestamp::from_second(today - 7 * DAY)?)
        .ending_at(Timestamp::from_second(today)?)
        .bucket_width(AnalyticsBucketWidth::V1d)
        .group_by(vec![AnalyticsCostReportGroupBy::Product]);

    let limits = PaginationLimits::new(10, 1_000)?;
    let mut pages = client
        .admin()?
        .analytics()
        .cost_report_pages(params, limits, None)?;
    while let Some(page) = pages.next().await {
        for bucket in page? {
            println!("{}", bucket.starting_at);
            for row in bucket.results {
                // Amounts are decimal strings in cents. Use a decimal type to add them up.
                println!(
                    "  {}: {} cents ({})",
                    row.product.as_deref().unwrap_or("other"),
                    row.amount,
                    row.currency
                );
            }
        }
    }
    Ok(())
}
