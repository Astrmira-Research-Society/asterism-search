# ⁂ Asterism

面向研究者与 AI 智能体的开源学术检索引擎，支持全文检索与引文核查。

[星芒研究社](https://astrmira.org/zh/) · [English](README.md)

**开发预览版**　Rust 库、命令行、只读 HTTP 服务与中英文独立站共用一套检索逻辑。当前可从源码构建。

## 本地运行

使用稳定版 Rust、Cargo 和本机 C/C++ 编译工具链。Windows 上请在已加载 Windows SDK 的 Visual Studio 开发者 PowerShell 中运行。

```sh
cargo build --release --locked
cargo run --release --locked -- index examples/excerpt.json
cargo run --release --locked -- search ordinary_binary_three_reduction
cargo run --release --locked -- serve
```

打开 [本地站点](http://127.0.0.1:7310/)。示例只收录一段原文。要导入研究社文库，先在相邻的官网仓库完成静态构建，再回到本仓库运行以下命令。

```sh
cargo run --release --locked -- index ../Astrmira-Research-Society
cargo run --release --locked -- serve
```

默认索引目录为 `indexes`。重新导入后重启服务即可读取新版。不同文库可以用 `--index-dir` 指向各自目录。独立文库可直接参考 [JSON 示例](examples/excerpt.json)。

[命令、HTTP 接口与向量服务配置](docs/usage.md) · [项目设计稿](docs/design.md)

## 从问题找到原文

《三对词的波斯特对应问题不可判定》一文中，哪条 Lean 定理给出了归约？

论文的[形式化验证一节](https://astrmira.org/papers/25297734/#formal-verification)区分了两个名字相近的定理。给出归约的是 `ordinary_binary_three_reduction`，断言不可判定的是 `ordinary_binary_three`。

Asterism 可以直接找到这一段，同时给出章节、[该版本的 DOI](https://doi.org/10.5281/zenodo.25297734)、原文和固定引用链接。在同一目录更新索引后，仍在馆藏内的论文可以按旧引用取回当时保存的文本。

## 现有功能

- **查找论文**　检索题名、作者、DOI 和正文。本地支持中文题名双字匹配和英文词项。跨语言语义检索可接向量服务。
- **定位证据**　按论文归组，展开上下文，区分目录、正文和参考文献。成果归属仍需结合原文判断。
- **核对引文**　为每段原文保留版本信息，以及对应的章节、页码或文本范围。
- **提供只读接口**　让读者和智能体使用同一套检索结果。

[星芒研究社文库](https://astrmira.org/zh/research/)是首个用于验证检索效果的文献集合。Asterism 独立于研究社官网开发，未来也可接入其他文库。

## 许可

软件采用 [Apache 2.0](LICENSE) 许可。[示例](examples/excerpt.json) 节选自 Xu Cao 和 Wenxuan Xiao 的[形式化验证一节](https://astrmira.org/papers/25297734/#para-117)，移除了排版标签并整理了空格，沿用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) 许可。论文、其他收录材料及[随附资源](docs/usage.md#assets)各自保留原许可。
