//! 本地文件的通用读写工具。

use std::{fs, io, path::Path};

/// 写入文件，必要时创建上级目录。
///
/// 先写临时文件再改名：避免写到一半中断时损坏原文件。
pub fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, contents)?;
    fs::rename(&tmp, path)
}
