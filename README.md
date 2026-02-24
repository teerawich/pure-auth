# pure-auth

## Rust Web Auth (RS256 + Zero-Unwrap)

โปรเจกต์ Web API Server ที่เน้นความปลอดภัยด้วยการใช้ JWT แบบ RS256 และการออกแบบโครงสร้างแบบ Robust Error Handling (Zero-unwrap policy) ในภาษา Rust

## 🏗️ Project Architecture

โปรเจกต์นี้ใช้โครงสร้างแบบ **Cargo Workspace** เพื่อแยกหน้าที่ (Separation of Concerns):

* `crates/auth-core`: Shared Library สำหรับการตรวจสอบสิทธิ์ (JWT Verification Logic, RS256, Key ID Handling) โดยใช้ `thiserror`.
* `crates/web-api`: Axum Web Server ที่ทำหน้าที่จัดการ Config, State และ API Endpoints โดยใช้ `anyhow`.



## 🛡️ Security Features (Phase 2)

* **Asymmetric Signing (RS256):** ใช้ Public Key ในการตรวจสอบ และ Private Key ในการลงนาม (Key ไม่รั่วง่าย)
* **Key Rotation (kid):** รองรับกุญแจหลายชุดพร้อมกันผ่าน Key ID ใน Header ของ Token
* **Strict Validation:** ตรวจสอบทั้ง `iss` (Issuer), `aud` (Audience) และ `exp` (Expiration)
* **Zero-unwrap Policy:** ระบบจะไม่มีการ Panic กลางคัน หากเกิดความผิดพลาดจะคืนค่าเป็น Result เสมอ

## 🚀 Getting Started

### 1. Prerequisites
* Rust 1.93.1+ (Edition 2024)
* OpenSSL (สำหรับสร้างกุญแจ)

### 2. Key Generation
สร้างกุญแจ RS256 สำหรับใช้ในระบบ:

```bash
mkdir keys
# กุญแจชุดที่ 1
openssl genpkey -algorithm RSA -out keys/private_v1.pem -pkeyopt rsa_keygen_bits:2048
openssl rsa -pubout -in keys/private_v1.pem -out keys/public_v1.pem
```

### 3. Key Generation
สร้างไฟล์ .env ที่ Root และกำหนดค่าดังนี้:
```bash
RUST_LOG=debug,web_api=debug,auth_core=debug
JWT_ISSUER=my-auth-server
JWT_AUDIENCE=my-api-service
JWT_KEYS=v1:keys/public_v1.pem,v2:keys/public_v2.pem
```

### 4. Running the Server
```bash
cargo run -p web-api
```

### 🛠️ Performance Design
* Shared State: ใช้ Arc<JwtVerifier> เพื่อแชร์กุญแจที่โหลดเข้า Memory ครั้งเดียวไปยังทุกๆ Thread

* In-memory Keys: ไม่มีการอ่านไฟล์กุญแจใหม่ระหว่าง Request (Zero Disk I/O during verification)

* Structured Logging: ใช้ tracing เพื่อติดตาม Latency และขั้นตอนการทำงานอย่างละเอียด

---
## 🔒 Security & Performance Checkpoint (สำหรับ README)

1.  **Security:** * ใน README ควรระบุชัดเจนเรื่องการ **ห้าม Commit `.env` และ `.pem`** เข้า Git (คุณอาจจะเพิ่มหัวข้อ "Security Warning" ไว้ด้วยก็ได้ครับ)
2.  **Performance:** * การระบุเรื่อง `Arc` และ `In-memory Keys` ช่วยให้คนรีวิวโค้ดเข้าใจว่าทำไมเราถึงออกแบบแบบนี้ (Design Rationale)
3.  **Algorithm Complexity:** * การใช้ตารางหรือลิสต์สั้นๆ อธิบายความสัมพันธ์ของ `auth-core` และ `web-api` จะช่วยลดความซับซ้อนให้กับผู้อ่านใหม่
4.  **Project Context:** * ระบุเวอร์ชันของ Rust และ Edition (2024) ไว้เสมอ เพราะฟีเจอร์บางอย่างในโค้ดเราอาจจะไม่รันในเวอร์ชันเก่า

---

### สรุปความคืบหน้า (Roadmap Status)
* [x] **Phase 1:** Shared Lib Logic (Complete)
* [x] **Phase 2:** Config & State Loading (Complete)
* [ ] **Phase 3:** Axum Middleware & Extractor (Next Step)
* [ ] **Phase 4:** Testing & Validation