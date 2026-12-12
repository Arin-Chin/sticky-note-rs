use rust_xlsxwriter::{Format, Workbook};

use crate::model::Note;

/// 把便签导出为 xlsx，返回写出的字节。
pub fn to_xlsx(notes: &[Note]) -> Result<Vec<u8>, String> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    sheet.set_name("便签").map_err(|e| e.to_string())?;

    let head = Format::new().set_bold();
    for (col, title) in ["内容", "颜色", "状态", "创建时间", "修改时间"].iter().enumerate() {
        sheet
            .write_string_with_format(0, col as u16, *title, &head)
            .map_err(|e| e.to_string())?;
    }
    sheet.set_column_width(0, 50).map_err(|e| e.to_string())?;
    sheet.set_column_width(3, 20).map_err(|e| e.to_string())?;
    sheet.set_column_width(4, 20).map_err(|e| e.to_string())?;

    for (i, note) in notes.iter().enumerate() {
        let row = i as u32 + 1;
        sheet.write_string(row, 0, &note.content).map_err(|e| e.to_string())?;
        sheet.write_string(row, 1, &note.color).map_err(|e| e.to_string())?;
        sheet
            .write_string(row, 2, if note.done { "已完成" } else { "待办" })
            .map_err(|e| e.to_string())?;
        sheet.write_string(row, 3, fmt_time(note.created_at)).map_err(|e| e.to_string())?;
        sheet.write_string(row, 4, fmt_time(note.updated_at)).map_err(|e| e.to_string())?;
    }

    wb.save_to_buffer().map_err(|e| e.to_string())
}

/// 毫秒时间戳 -> "YYYY-MM-DD HH:MM:SS"（本地时区由前端负责，这里用 UTC+8 固定偏移以对齐原程序）。
pub fn stamp_for_filename(ms: u64) -> String {
    let full = fmt_time(ms);
    full.replace(['-', ':'], "").replace(' ', "-")
}

fn fmt_time(ms: u64) -> String {
    const OFFSET_SECS: i64 = 8 * 3600;
    let secs = (ms / 1000) as i64 + OFFSET_SECS;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// Howard Hinnant 的 days->civil 算法（1970-01-01 起的天数）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Note;

    fn note(id: &str) -> Note {
        Note {
            id: id.into(),
            content: "测试内容".into(),
            color: "#ffffff".into(),
            done: false,
            created_at: 1_700_000_000_000,
            updated_at: 1_700_000_000_000,
            order: 0,
            history: Vec::new(),
        }
    }

    #[test]
    fn xlsx_is_zip_with_content() {
        let buf = to_xlsx(&[note("a")]).expect("export ok");
        assert_eq!(&buf[0..2], b"PK", "xlsx 是 zip 容器");
        assert!(buf.len() > 1000, "导出内容非空");
    }

    #[test]
    fn time_formatting() {
        // 1700000000s = 2023-11-14 22:13:20 UTC -> +8 = 2023-11-15 06:13:20
        assert_eq!(fmt_time(1_700_000_000_000), "2023-11-15 06:13:20");
        assert_eq!(fmt_time(0), "1970-01-01 08:00:00");
    }

    #[test]
    fn filename_stamp() {
        assert_eq!(stamp_for_filename(1_700_000_000_000), "20231115-061320");
    }
}
