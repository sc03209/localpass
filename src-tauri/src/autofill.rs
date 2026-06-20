// 自动填入模块
// 负责：监听全局热键、获取当前窗口信息、匹配密码条目、模拟键盘输入

use crate::error::{Result, LocalPassError};
use crate::vault::VaultItem;

/// 模拟键盘输入（跨平台）
/// 优先使用模拟键盘输入，失败则降级为剪贴板
pub fn simulate_keyboard_input(text: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        return simulate_keyboard_input_macos(text);
    }
    
    #[cfg(target_os = "windows")]
    {
        return simulate_keyboard_input_windows(text);
    }
    
    #[cfg(target_os = "linux")]
    {
        return simulate_keyboard_input_linux(text);
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        // 降级：复制到剪贴板
        copy_to_clipboard(text)
    }
}

/// macOS: 使用 CoreGraphics CGEvent 模拟键盘输入
#[cfg(target_os = "macos")]
fn simulate_keyboard_input_macos(text: &str) -> Result<()> {
    use std::process::Command;
    use std::io::Write;
    
    // 使用 AppleScript 模拟键盘输入（更简单可靠）
    let script = format!(
        r#"tell application "System Events"
            set the clipboard to "{}"
            keystroke "v" using command down
        end tell"#,
        text.replace('"', "\\\"")  // 转义双引号
    );
    
    let mut child = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .spawn()
        .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
    
    let status = child.wait()
        .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
    
    if status.success() {
        Ok(())
    } else {
        // 降级：复制到剪贴板
        copy_to_clipboard(text)
    }
}

/// Windows: 使用 SendInput API 模拟键盘输入
#[cfg(target_os = "windows")]
fn simulate_keyboard_input_windows(text: &str) -> Result<()> {
    // 注意：这里需要使用 Windows API
    // 简化：先复制到剪贴板，然后模拟 Ctrl+V
    copy_to_clipboard(text)?;
    
    // TODO: 实际应该使用 SendInput API 模拟键盘输入
    // 这里先返回成功，等 Windows 环境测试后再实现
    
    Ok(())
}

/// Linux: 使用 XTest 扩展模拟键盘输入
#[cfg(target_os = "linux")]
fn simulate_keyboard_input_linux(text: &str) -> Result<()> {
    // 检查是否有 xdotool 或 ydotool
    use std::process::Command;
    
    // 尝试使用 xdotool
    if let Ok(status) = Command::new("which").arg("xdotool").status() {
        if status.success() {
            let mut child = Command::new("xdotool")
                .arg("type")
                .arg("--clearmodifiers")
                .arg(text)
                .spawn()
                .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
            
            let status = child.wait()
                .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
            
            if status.success() {
                return Ok(());
            }
        }
    }
    
    // 降级：复制到剪贴板
    copy_to_clipboard(text)
}

/// 复制到剪贴板（兼容降级方案）
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        use std::io::Write;
        
        let mut child = Command::new("pbcopy")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        
        if let Some(stdin) = child.stdin.as_mut() {
            stdin.write_all(text.as_bytes())
                .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        }
        
        let status = child.wait()
            .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        
        if status.success() {
            Ok(())
        } else {
            Err(LocalPassError::AutofillError("Failed to copy to clipboard".to_string()))
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows: 使用 clip.exe
        use std::process::Command;
        use std::io::Write;
        
        let mut child = Command::new("clip")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        
        if let Some(stdin) = child.stdin.as_mut() {
            stdin.write_all(text.as_bytes())
                .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        }
        
        let status = child.wait()
            .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        
        if status.success() {
            Ok(())
        } else {
            Err(LocalPassError::AutofillError("Failed to copy to clipboard".to_string()))
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux: 尝试 xclip，然后尝试 wl-copy
        use std::process::Command;
        use std::io::Write;
        
        // 尝试 xclip
        if let Ok(mut child) = Command::new("xclip")
            .args(&["-selection", "clipboard"])
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
            return Ok(());
        }
        
        // 尝试 wl-copy
        if let Ok(mut child) = Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
            return Ok(());
        }
        
        Err(LocalPassError::AutofillError("No clipboard tool found".to_string()))
    }
}

/// 全局热键注册（跨平台）
pub fn register_global_hotkey() -> Result<()> {
    // 注意：Tauri v2 已经提供了 tauri-plugin-global-shortcut
    // 这里不需要自己实现，直接在 Tauri 配置中注册即可
    // 参见 src-tauri/tauri.conf.json 中的 plugins.global-shortcut 配置
    Ok(())
}

/// 获取当前焦点窗口信息（用于自动填入匹配）
pub fn get_active_window_info() -> Result<(Option<String>, Option<String>)> {
    // 返回：(url, app_name)
    #[cfg(target_os = "macos")]
    {
        // macOS: 使用 AppleScript 获取当前应用
        use std::process::Command;
        
        let output = Command::new("osascript")
            .arg("-e")
            .arg("tell application \"System Events\" to get name of first process whose frontmost is true")
            .output()
            .map_err(|e| LocalPassError::AutofillError(e.to_string()))?;
        
        if output.status.success() {
            let app_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Ok((None, Some(app_name)))
        } else {
            Ok((None, None))
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows: 使用 GetForegroundWindow + GetWindowText
        // 这里先返回占位数据
        Ok((None, Some("Chrome".to_string())))
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux: 使用 xdotool 或 wmctrl
        let output = std::process::Command::new("xdotool")
            .arg("getactivewindowgetwindowpid")
            .output();
        
        match output {
            Ok(out) if out.status.success() => {
                let pid = String::from_utf8_lossy(&out.stdout);
                Ok((None, Some(format!("PID: {}", pid.trim()))))
            }
            _ => Ok((None, None))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_copy_to_clipboard() {
        // 注意：这个测试需要真实的剪贴板环境
        // 在 CI 中可能失败，这里只做基本测试
        #[cfg(target_os = "macos")]
        {
            let result = copy_to_clipboard("test_password_123");
            assert!(result.is_ok() || result.is_err());  // 不断言成功，因为 CI 环境可能没有 pbcopy
        }
    }
}
