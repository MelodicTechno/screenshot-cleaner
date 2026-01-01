use chrono::{DateTime, Local, NaiveDate};
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(author, version, about = "删除指定日期之前的Windows屏幕截图", long_about = None)]
struct Args {
    /// 日期格式：年_月_日 (例如：2023_12_25)
    #[arg(short, long)]
    date: String,
    
    /// 屏幕截图文件夹路径（可选，默认使用Windows默认路径）
    #[arg(short, long, default_value = "C:\\Users\\lenovo\\Pictures\\Screenshots")]
    path: String,
    
    /// 确认删除（默认只显示将要删除的文件）
    #[arg(short, long)]
    confirm: bool,
}

fn parse_date(date_str: &str) -> Result<NaiveDate, String> {
    let parts: Vec<&str> = date_str.split('_').collect();
    if parts.len() != 3 {
        return Err("日期格式错误！请使用 年_月_日 格式，例如：2023_12_25".to_string());
    }
    
    let year = parts[0].parse::<i32>().map_err(|_| "年份必须是数字")?;
    let month = parts[1].parse::<u32>().map_err(|_| "月份必须是数字")?;
    let day = parts[2].parse::<u32>().map_err(|_| "日期必须是数字")?;
    
    NaiveDate::from_ymd_opt(year, month, day)
        .ok_or_else(|| "无效的日期".to_string())
}

fn get_file_creation_date(path: &Path) -> Option<DateTime<Local>> {
    // Windows系统下获取文件创建时间
    if let Ok(metadata) = fs::metadata(path) {
        if let Ok(created) = metadata.created() {
            let datetime: DateTime<Local> = created.into();
            return Some(datetime);
        }
    }
    None
}

fn is_screenshot_file(filename: &str) -> bool {
    // 检查是否为常见的截图文件格式
    let extensions = [".png", ".jpg", ".jpeg", ".bmp", ".gif", ".tiff"];
    let lower_filename = filename.to_lowercase();
    
    extensions.iter().any(|ext| lower_filename.ends_with(ext))
}

fn find_screenshots_before_date(
    dir_path: &Path,
    cutoff_date: NaiveDate,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut files_to_delete = Vec::new();
    
    for entry in WalkDir::new(dir_path).max_depth(1) {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if is_screenshot_file(filename) {
                    if let Some(creation_date) = get_file_creation_date(path) {
                        let file_date = creation_date.date_naive();
                        
                        if file_date < cutoff_date {
                            files_to_delete.push(path.to_path_buf());
                        }
                    }
                }
            }
        }
    }
    
    Ok(files_to_delete)
}

fn delete_files(files: &[PathBuf]) -> Result<(), Box<dyn std::error::Error>> {
    for file in files {
        match fs::remove_file(file) {
            Ok(_) => println!("已删除: {}", file.display()),
            Err(e) => eprintln!("删除失败 {}: {}", file.display(), e),
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    println!("屏幕截图清理工具");
    println!("================");
    
    // 解析日期
    let cutoff_date = parse_date(&args.date)?;
    println!("目标日期: {}", cutoff_date);
    
    // 检查文件夹路径
    let screenshots_path = Path::new(&args.path);
    if !screenshots_path.exists() {
        return Err(format!("文件夹不存在: {}", args.path).into());
    }
    
    println!("扫描文件夹: {}", screenshots_path.display());
    
    // 查找需要删除的截图文件
    let files_to_delete = find_screenshots_before_date(screenshots_path, cutoff_date)?;
    
    if files_to_delete.is_empty() {
        println!("没有找到需要删除的截图文件。");
        return Ok(());
    }
    
    println!("\n找到 {} 个截图文件需要删除:", files_to_delete.len());
    for file in &files_to_delete {
        if let Some(creation_date) = get_file_creation_date(file) {
            println!("  {} (创建日期: {})", file.display(), creation_date.format("%Y-%m-%d"));
        } else {
            println!("  {} (无法获取创建日期)", file.display());
        }
    }
    
    if args.confirm {
        println!("\n确认删除这些文件？(y/N): ");
        use std::io::{self, Write};
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        
        if input.trim().eq_ignore_ascii_case("y") {
            delete_files(&files_to_delete)?;
            println!("删除完成！");
        } else {
            println!("取消删除操作。");
        }
    } else {
        println!("\n提示: 使用 --confirm 参数来实际删除这些文件");
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;
    
    #[test]
    fn test_parse_date() {
        assert!(parse_date("2023_12_25").is_ok());
        assert!(parse_date("2023_13_25").is_err()); // 无效月份
        assert!(parse_date("invalid").is_err()); // 无效格式
    }
    
    #[test]
    fn test_is_screenshot_file() {
        assert!(is_screenshot_file("screenshot.png"));
        assert!(is_screenshot_file("image.JPG"));
        assert!(!is_screenshot_file("document.txt"));
        assert!(!is_screenshot_file("video.mp4"));
    }
}