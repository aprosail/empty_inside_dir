# 清空目录内容

[en(English)](./README.md) |
[zh(中文)](./README_zh.md)

清空目录(文件夹)的内容而不删除目录本身。此库极简。

## 使用方法

参数签名是 `impl AsRef<Path>`，
这意味着它可以接受任何实现了 `AsRef<Path>` 的类型，
例如 `&Path`、`PathBuf`、`String`、`&str` 等。

```rust
use empty_inside_dir::empty_dir;

fn main() -> Result<(), std::io::Error> {
    ...
    empty_dir("xxx")?;
    Ok(())
}
```

## 特性

- **安全**: 仅对目录进行操作，对文件返回错误。
- **幂等**: 对于不存在的路径返回 `Ok(())`。
- **递归**: 删除所有内容，包括子目录。
- **保留目录**: 目录本身保持完整。

## 开源许可证

本库以 [Apache 2.0 许可证](./LICENSE) 开源。
