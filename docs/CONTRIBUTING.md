# 贡献指南 / Contributing Guidelines

感谢你对 Xiaozhi Linux 项目的贡献！/ Thank you for contributing to Xiaozhi Linux!

## 分支说明 / Branch

- 可以直接向 **`main`** 分支提交 Pull Request。
- PRs can be submitted directly to the **`main`** branch.

## 提交前检查 / Pre-PR Checks

1. **编译验证 / Build**: 确保本地编译通过（`cargo check` / `cargo build`）。涉及平台相关改动时，可按需使用 `scripts/` 下的脚本测试交叉编译。
2. **功能验证 / Test**: 对改动的功能进行验证，确保未破坏原有核心流程。
3. **代码整洁 / Cleanup**: 尽量保持与现有代码一致的风格（可运行 `cargo fmt`），避免引入明显编译警告或提交临时文件。

## 提交流程 / PR Process

1. Fork 本仓库。
2. 创建功能分支：`git checkout -b feature/your-change`。
3. 提交修改并推送到你的仓库。
4. 向本仓库的 **`main`** 分支提交 Pull Request，并简要填写模板。

## 问题反馈 / Issues

发现 bug 或有新功能建议，欢迎提交 Issue 讨论。
If you find a bug or have a feature idea, feel free to open an Issue.
