<div style="background-color: #d9d9d9; padding: 16px; border-radius: 6px; color: #000000;">

**Unofficial, modified version** This is a personal fork of [microsoft/RustTraining](https://github.com/microsoft/RustTraining). It contains only the Python book, which is being updated for newer Python and Rust versions. The other six books were removed. It is not affiliated with, sponsored by, or endorsed by Microsoft. For the original material, see the [upstream site](https://microsoft.github.io/RustTraining/).

</div>

<div style="background-color: #d9d9d9; padding: 16px; border-radius: 6px; color: #000000;">

**License** This project is dual-licensed under the [MIT License](LICENSE) and [Creative Commons Attribution 4.0 International (CC-BY-4.0)](LICENSE-DOCS).

</div>

<div style="background-color: #d9d9d9; padding: 16px; border-radius: 6px; color: #000000;">

**Trademarks** This project may contain trademarks or logos for projects, products, or services. Authorized use of Microsoft trademarks or logos is subject to and must follow [Microsoft's Trademark & Brand Guidelines](https://www.microsoft.com/en-us/legal/intellectualproperty/trademarks/usage/general). Use of Microsoft trademarks or logos in modified versions of this project must not cause confusion or imply Microsoft sponsorship. Any use of third-party trademarks or logos are subject to those third-party's policies.

</div>

# Rust for Python Programmers

A training course that teaches Rust to Python developers.

This material combines original content with ideas and examples inspired by some of the best resources in the Rust ecosystem. The goal is to present an in-depth, technically accurate curriculum that weaves together knowledge scattered across books, blogs, conference talks, and video series into a cohesive, pedagogically structured experience.

> **Disclaimer:** This book is training material, not an authoritative reference. While we strive for accuracy, always verify critical details against the [official Rust documentation](https://doc.rust-lang.org/) and the [Rust Reference](https://doc.rust-lang.org/reference/).

### Inspirations & Acknowledgments

- [**The Rust Programming Language**](https://doc.rust-lang.org/book/) — the foundation everything builds on
- [**Jon Gjengset**](https://www.youtube.com/c/JonGjengset) — deep-dive streams on advanced Rust internals, `Crust of Rust` series
- [**withoutboats**](https://without.boats/blog/) — async design, `Pin`, and the futures model
- [**fasterthanlime (Amos)**](https://fasterthanli.me/) — systems programming from first principles, engaging long-form explorations
- [**Mara Bos**](https://marabos.nl/) — *Rust Atomics and Locks*, concurrency primitives
- [**Aleksey Kladov (matklad)**](https://matklad.github.io/) — Rust analyzer insights, API design, error handling patterns
- [**Niko Matsakis**](https://smallcultfollowing.com/babysteps/) — language design, borrow checker internals, Polonius
- [**Rust by Example**](https://doc.rust-lang.org/rust-by-example/) and [**Rustonomicon**](https://doc.rust-lang.org/nomicon/) — practical patterns and unsafe deep-dives
- [**This Week in Rust**](https://this-week-in-rust.org/) — community discoveries that shaped many examples
- [**Binary Musings - Tag(Rust)**](https://binarymusings.org/posts/category/rust/) — Deep dive into Rust internals 
- …and many others in the **Rust community at large** whose blog posts, conference talks, RFCs, and forum discussions have informed this material — too numerous to list individually, but deeply appreciated

## 📖 Start Reading

The chapters are in [`python-book/src`](python-book/src/SUMMARY.md). They include Mermaid diagrams, editable Rust playgrounds, and exercises.

> **Local preview:** For offline reading or while contributing ([install Rust](https://rustup.rs/) first):
> ```
> git clone https://github.com/grigsos/RustTraining.git
> cd RustTraining
> cargo install mdbook mdbook-mermaid
> cargo xtask serve    # http://localhost:3000
> ```

---

## 🔧 For Maintainers

<details>
<summary>Building, serving, and editing the book locally</summary>

### Prerequisites

Install [Rust via **rustup**](https://rustup.rs/) if you haven't already, then:

```bash
cargo install mdbook@0.4.52 mdbook-mermaid@0.14.0
```

### Clone the repo

```bash
git clone https://github.com/grigsos/RustTraining.git
cd RustTraining
```

### Build & serve

```bash
cargo xtask build               # Build the book into site/ (local preview)
cargo xtask serve               # Build and serve at http://localhost:3000
cargo xtask deploy              # Build the book into docs/ (for GitHub Pages)
cargo xtask clean               # Remove site/ and docs/
```

To serve the book directly with mdBook:

```bash
cd python-book && mdbook serve --open    # http://localhost:3000
```

### Deployment

The site auto-deploys to GitHub Pages on push to `main` via `.github/workflows/pages.yml`. No manual steps needed.

</details>

