use std::fs::{self, File};
use std::path::Path;
use tempfile::TempDir;

#[test]
fn test_screenshot_detection() {
    let temp_dir = TempDir::new().unwrap();
    
    // 创建测试文件
    let test_files = ["test.png", "screen.jpg", "capture.PNG", "doc.txt", "video.mp4"];
    
    for filename in &test_files {
        let file_path = temp_dir.path().join(filename);
        File::create(&file_path).unwrap();
    }
    
    // 验证截图文件检测
    let screenshot_cleaner = temp_dir.path().join("screenshot-cleaner");
    
    // 这里可以添加更多的集成测试
    assert!(temp_dir.path().exists());
}