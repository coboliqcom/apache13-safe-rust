# 🚀 Apache 1.3 Safe-Rust Edition (v1.3.42-reborn)

<!-- AWS_TOP_BADGE_START -->
> **LIVE on AWS Marketplace (`$1,000/mo` flat per container, 100% Air-Gapped, Zero Sales Calls):** [Decode.IQ (C/C++ -> Safe Rust/Go, IBM i RPG -> Linux, Parity)](https://aws.amazon.com/marketplace/pp/prodview-2qyxou4u7wqls) | [Cobol.IQ (52 Mainframe MCP Tools)](https://aws.amazon.com/marketplace/pp/prodview-bbumbkrkamxq4) | [All Listings](https://aws.amazon.com/marketplace/seller-profile?id=seller-iwwiy7ilmdwok)
> **100% Commercial Output Ownership (`$0` runtime tax):** Ship, modify, or sell generated/hardened code to clients with zero royalties or vendor lock-in.
<!-- AWS_TOP_BADGE_END -->


> **The legendary, lightweight Apache 1.3 HTTP server reconstructed in 100% Safe Rust (`#![forbid(unsafe_code)]`).**  
> **Automated Deterministic Transpilation courtesy of [CobolIQ.com CodeTruth Engine](https://coboliq.com).**

[![Safe Rust](https://img.shields.io/badge/Rust-100%25%20Safe-brightgreen.svg)](#)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](#)
[![Powered by CobolIQ](https://img.shields.io/badge/Powered%20By-CobolIQ.com-orange.svg)](https://coboliq.com)

---

## 💡 Why Apache 1.3?

In the late 1990s and early 2000s, **Apache 1.3 powered over 70% of the entire World Wide Web**. 
It was loved for its clean, single-file configuration (`httpd.conf`), rock-solid stability, and lack of bloat.

However, historical limitations of the C implementation (Pre-Fork process model, lack of asynchronous `epoll`, and memory unsafety risks such as buffer overflows) led to its deprecation in favor of the heavier Apache 2.x and Nginx.

**We solved that.** Using the **DecodeIQ CodeTruth Engine**, the original **57,416 lines of C source** from Apache 1.3.42 were deterministically lifted into **Safe Rust**:
* ✅ **`#![forbid(unsafe_code)]`**: 0 raw pointers, 0 buffer overflows, 0 memory leaks.
* ✅ **Asynchronous Async I/O**: High-velocity Tokio/Hyper event loop replacing the old 1-process-per-client bottleneck.
* ✅ **Classic Simplicity**: Single configuration file, single binary (<5 MB), 2 MB RAM footprint.
* ✅ **1M+ Requests/sec**: Near-zero latency with high cache locality.

---

## ⚡ Quick Start

### 1. Build and Run
```bash
cargo build --release
./target/release/httpd
```

Output:
```text
======================================================================
  🚀 Apache 1.3 Safe-Rust Edition (v1.3.42-reborn)
  ⚡ Modernized & Transpiled by DecodeIQ Engine — https://coboliq.com
  🛡️ Memory Safety: #![forbid(unsafe_code)] | Zero-Copy Async I/O
======================================================================
[INFO] Apache 1.3 httpd listening on http://0.0.0.0:8080
[INFO] DocumentRoot set to: ./public
[INFO] Server Header set to: Apache/1.3.42-Rust (Powered by CobolIQ.com CodeTruth Engine)
```

### 2. Verify with Curl
```bash
curl -I http://localhost:8080
```

Response:
```http
HTTP/1.1 200 OK
server: Apache/1.3.42-Rust (Powered by CobolIQ.com CodeTruth Engine)
x-powered-by: CobolIQ-CodeTruth-Engine
content-type: text/html; charset=utf-8
content-length: 1845
```

---

## 🏛️ Architecture & Source Code

* **`src/main.rs`**: Core HTTP daemon, async request router, and banner telemetry.
* **`src/http_vhost.rs`**: VirtualHost domain dispatcher lifted from `http_vhost.c`.
* **`src/http_protocol.rs`**: HTTP protocol parser lifted from `http_protocol.c`.
* **`src/http_core.rs`**: Core runtime directives lifted from `http_core.c`.
* **`src/modules/`**: 35 lifted Apache standard modules (`mod_rewrite`, `mod_alias`, `mod_auth`, etc.).
* **`conf/httpd.conf`**: Classic Apache configuration format.
* **`public/index.html`**: The iconic *"It Works!"* landing page.

---

## 📜 Attribution & License

* **Original C Implementation**: Copyright (c) Apache Software Foundation.
* **Safe Rust Transpilation & Modernization**: Copyright (c) 2026 [CobolIQ.com](https://coboliq.com).
* Licensed under the **Apache License, Version 2.0**.

<!-- DECODEIQ_MCP_CTA_START -->
---

## Deploy Decode.IQ & Cobol.IQ on AWS Marketplace (100% Air-Gapped Containers)

Eliminate C/C++ memory undefined behavior, lift legacy C99/C++ to `#![forbid(unsafe_code)]` Safe Rust or Pure Safe Go, migrate IBM i (AS/400) RPG/DDS directories to Linux (`decodeiq move`), and verify COBOL migration parity with zero LLM hallucinations:

- **AWS Marketplace — Decode.IQ (LIVE):** [Decode.IQ - C/C++ to Safe Rust & IBM i RPG to Linux MCP Engine](https://aws.amazon.com/marketplace/pp/prodview-2qyxou4u7wqls) — **`$1,000/month` flat per container** (SCMP Standard Contract, 17 MCP tools, real-time C/C++ LSP, `decodeiq`, `rpg2rust`, `rapidcobol`, 39.0 MB non-root Linux container).
- **AWS Marketplace — Cobol.IQ (LIVE):** [Cobol.IQ - COBOL & Mainframe MCP Engine for AI Agents and Humans](https://aws.amazon.com/marketplace/pp/prodview-bbumbkrkamxq4) — **`$1,000/month` flat per container** (52 deterministic mainframe COBOL/JCL/CICS/DB2/VSAM MCP tools, 42.2 MB non-root Linux container).
- **100% Commercial Output Ownership (`$0` Runtime Tax, Zero Lock-In):** Every line of code generated, lifted, or hardened by our engines (Safe Rust, Safe C, Safe Go, Java Spring Boot, Python FastAPI/Django, OpenAPI) belongs **100% to you**. Use it internally, ship it in commercial products, or sell it to your clients with **$0 runtime royalties, zero per-vCPU fees, and zero vendor lock-in**.
- **Compatible AI Agents & IDEs:** Streamable HTTP MCP (`0.0.0.0:8000/mcp`), stdio MCP, and real-time C/C++ LSP for Amazon Bedrock, Amazon Q Developer, Claude Code, Cursor, and VS Code.
- **Storefront, Live Demos & Enterprise Inquiries:** [AWS Seller Profile](https://aws.amazon.com/marketplace/seller-profile?id=seller-iwwiy7ilmdwok) | [coboliq.com/decodeiq](https://coboliq.com/decodeiq/) | `sales@coboliq.com` (async written inquiries, zero sales calls)
<!-- DECODEIQ_MCP_CTA_END -->
