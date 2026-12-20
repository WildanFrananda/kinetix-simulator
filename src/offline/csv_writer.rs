use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use crate::domain::entities::DailySkuDemandRecord;
use crate::error::SimResult;

pub fn write_daily_sku_demand_csv(
    rows: &[DailySkuDemandRecord],
    output_path: &Path,
) -> SimResult<usize> {
    let file = File::create(output_path)?;
    let mut writer = BufWriter::new(file);
    writeln!(
        writer,
        "date,sku,category_slug,category_id,merchant_principal_id,units_sold,order_count,gross_revenue_idr,avg_unit_price_idr,avg_discount_ratio,is_flash_sale_day,is_payday,is_twin_date,is_harbolnas,is_ramadan,is_lebaran,is_weekend,day_of_week,calendar_regime"
    )?;
    for row in rows {
        writeln!(
            writer,
            "{},{},{},{},{},{},{},{},{:.2},{:.6},{},{},{},{},{},{},{},{},{}",
            row.date,
            row.sku,
            row.category_slug,
            row.category_id,
            row.merchant_principal_id,
            row.units_sold,
            row.order_count,
            row.gross_revenue_idr,
            row.avg_unit_price_idr,
            row.avg_discount_ratio,
            row.is_flash_sale_day,
            row.is_payday,
            row.is_twin_date,
            row.is_harbolnas,
            row.is_ramadan,
            row.is_lebaran,
            row.is_weekend,
            row.day_of_week,
            row.calendar_regime
        )?;
    }
    writer.flush()?;
    return Ok(rows.len());
}
