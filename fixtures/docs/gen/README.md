# fixtures/docs 生成说明

本目录只放生成命令与基线记录；生成器位于 `scripts/fixtures_docs/`。

## 约束

- 全部样例为**自建合成**，不抓取、不引用真实受版权文档。
- 生成器只使用 Python 标准库，不联网、不写临时文件。
- 每个样例有大小上限，总量不超过 2 MiB。

## 命令

```zsh
cd "$(git rev-parse --show-toplevel)"
python3 -B scripts/fixtures_docs/make_md.py
python3 -B scripts/fixtures_docs/make_pdf.py
python3 -B scripts/fixtures_docs/make_docx.py
cargo run -p sc-tools --bin gen_docs
```

`encrypted_*.pdf` 需要 `sc-parser` 的 `fixture-gen` feature（写盘只发生在 `sc-tools`）。

## 红线

- 不出现 API 密钥或其字段名。
- 不出现绝对主目录路径。
- 不出现云模型私有目录。
- 不生成 JavaScript 文件；HTML 片段只作为 Markdown 文本样例。
## sha256 基线（2026-11-23）

生成后以 `shasum -a 256 fixtures/docs/rt03/* fixtures/docs/edge/*` 复核；任何一项变化都必须同步更新金标。

```
cc74e94e09aadd055420a6d930b48c3f9981f02c2efad6b55121ee268c6c6f39  fixtures/docs/rt03/course_notes.docx
b1f8051a085c803ef43b7db3d63f5224fb8f068f9010b805e184b7274189e7e7  fixtures/docs/rt03/notes.md
d1dc9913e7867afe8470d9dc0a72dadc9dad543fafdbcfa9118695da39a01a9d  fixtures/docs/rt03/paper_two_column.pdf
56aa4e68075c8562d214fb945caa7bb549d730f060e1fe654562437dc9a87268  fixtures/docs/rt03/scanned.pdf
34e99b3adaefb6b5f524a91b1fafd52474ec6bc8a8e6a6defd11420e63b50566  fixtures/docs/edge/corrupt.pdf
f233865933fb997490b1671b35a38340133d0cd89233745246c8b161721a15f1  fixtures/docs/edge/deep_objects.pdf
f567586a225b92291446d39490da970cea5247515acae7509f6702e6a5444091  fixtures/docs/edge/encrypted_owner_only.pdf
3b57a1569448298b6fbe17b7208a11a0dbdd174a5e8e8c30fd43925f4cff917f  fixtures/docs/edge/encrypted_r6.pdf
3336043a05299f3bf82de0d62b7c335b17d837010e054efcb8b1deb3138df2fb  fixtures/docs/edge/encrypted_user_password.pdf
1ce9874a5683addd4bf3bf83845e4a4671dfde0c851501396346b26d20f4775e  fixtures/docs/edge/front_matter.md
7243e3a55253cc8ec02bdd1a821e3e690235dde426057fa24eb317c6b411acf4  fixtures/docs/edge/invalid_utf8.md
a899fb4496afa7230c378d5be03cf3461990994993110fd2dad3257111081275  fixtures/docs/edge/legacy.doc
fa728219a20473b4ed7e5c8650c5b14680dbdf65face7fcec73c62c8d2a0422c  fixtures/docs/edge/missing_document.docx
b69dd17854e75e1a7b40efebae87e1453874caee52aa749b9f6874892fd93c33  fixtures/docs/edge/pages_501.pdf
2b8d4461a3086863a9ec6d13640019d721bcde2b78de1fae78d126c221781709  fixtures/docs/edge/zip_bomb.docx
```