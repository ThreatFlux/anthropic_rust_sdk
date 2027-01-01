//! Cost of the last seven full days by product, from the organization's analytics.
//!
//! Requires ANTHROPIC_ADMIN_KEY for the report, and ANTHROPIC_API_KEY because
//! `Client::from_env` reads it. Only reads data.

use futures::StreamExt;
use std::io::Write;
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
    let today = Timestamp::from_second(now - now % DAY)?;
    run(&client, today, &mut std::io::stdout().lock()).await
}

/// Print the costs of the seven days before `today`.
pub async fn run(
    client: &Client,
    today: Timestamp,
    out: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Timestamp::from_second(today.as_second() - 7 * DAY)?;
    let params = AnalyticsCostReportListParams::new(start)
        .ending_at(today)
        .bucket_width(AnalyticsBucketWidth::V1d)
        .group_by(vec![AnalyticsCostReportGroupBy::Product]);

    let limits = PaginationLimits::new(10, 1_000)?;
    let mut pages = client
        .admin()?
        .analytics()
        .cost_report_pages(params, limits, None)?;
    let mut rows = 0;
    while let Some(page) = pages.next().await {
        // A day without costs has a bucket without rows.
        for bucket in page?.into_iter().filter(|day| !day.results.is_empty()) {
            writeln!(out, "{}", bucket.starting_at)?;
            for row in bucket.results {
                rows += 1;
                // Amounts are decimal strings in cents. Use a decimal type to add them up.
                writeln!(
                    out,
                    "  {}: {} cents ({})",
                    row.product.as_deref().unwrap_or("other"),
                    row.amount,
                    row.currency
                )?;
            }
        }
    }
    if rows == 0 {
        writeln!(out, "No costs from {start} to {today}.")?;
    }
    Ok(())
}
