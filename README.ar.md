<div dir="rtl" align="right">

[English](README.md) | **العربية**

# Aether

نموذج أولي مبكر لنظام تشغيل نظير إلى نظير (P2P) بلغة Rust ضمن `no_std`، بتشفيره الخاص المقاوم للحوسبة الكمية، وأمان القدرات، والتخزين المعنون بالمحتوى، وأنواع CRDT، ونقل عبر UDP. بلا حزم خارجية.

<p>
  <a href="https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Sifr-Dev/Aether/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Rust stable" src="https://img.shields.io/badge/RUST-STABLE-dea584?logo=rust&logoColor=white">
  <img alt="Tests: 64 passing" src="https://img.shields.io/badge/TESTS-64_PASSING-39c5cf">
  <img alt="License: MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043">
</p>

## اقرأ هذا قبل أي شيء

- **لا تستخدمه لأغراض أمنية.** توقيع ML-DSA والتحقق منه لا يطابقان FIPS 204 بعد: تنجح الاختبارات الداخلية، لكن متجهات الاختبار الرسمية تفشل ولا تُقبل التواقيع الرسمية.
- **لا توجد شبكة حقيقية بعد.** بحث DHT على الشبكة، واكتشاف المسارات، وعبور NAT، والدوائر متعددة القفزات، ومفاتيح مسار onion كلها هياكل فارغة.
- **اختُبر على loopback فقط.** تجري المصافحة عبر UDP محلي، ولا يوجد اختبار على الإنترنت أو شبكات تفقد الحزم.

تحمل كل حزمة والمنتج والمستودع الاسم نفسه: Aether
(حزم `aether-*`، والمستودع `https://github.com/Sifr-Dev/Aether`).

## نظرة عامة

Aether نظام P2P متكامل رأسيًا: تشفير ما بعد كمي (ML-KEM-1024 وML-DSA-87)، وأمان قائم على القدرات (capabilities)، وتخزين معنون بالمحتوى، وCRDTs، ونقل عبر UDP، وكل ذلك مكتوب دون أي حزم خارجية. كل مكتبة تحمل `#![no_std]` مع `extern crate alloc`؛ وتبنى الحزم نفسها على Linux اليوم، بينما يبقى استهداف نواة مصغّرة مخصصة هدفًا بعيد المدى.

هذا نموذج أولي في مرحلة مبكرة، وليس نظام تشغيل موزعًا عاملًا. مصافحة UDP والتجزئات وAEAD وفحوص القدرات وشجرة Merkle وترميز المحو منفّذة ومختبرة. أما RPCs توجيه DHT واكتشاف مسارات الشبكة المتداخلة والتخزين الموزع وتنفيذ WASM والواجهة وكل التطبيقات فغير مكتملة أو هياكل فارغة.

## الإمكانات الحالية

- **SHA-3 / SHAKE** — تنفيذ Keccak-f[1600] مع SHA3-256/512 وSHAKE128/256؛ ثوابت الجولات وإزاحات rho مولّدة من صيغ رياضية. الملف: `libs/aether-hash/src/sha3.rs`؛ خمسة اختبارات تتضمن متجهات NIST للسلسلة الفارغة (`cargo test --workspace`).
- **ML-KEM-1024** — تنفيذ كامل لـ NTT وCPAPKE وCCAKEM في `libs/aether-crypto/src/kyber.rs`؛ ثلاثة اختبارات وحدات وأربعة متجهات NIST ACVP رسمية لتوليد المفاتيح والتغليف وفك التغليف: `cargo test -p aether-crypto --features test-vectors`.
- **ML-DSA-87** — تنفيذ كامل لـ NTT وتوليد المفاتيح في `libs/aether-crypto/src/dilithium.rs`؛ توليد المفاتيح مطابق لـ FIPS 204 ويجتاز متجهه الرسمي. التوقيع والتحقق يعملان داخليًا في اختبار الذهاب والعودة لكنهما **ليسا متوافقين مع FIPS 204 بعد**؛ اختبارات التوقيع/التحقق الرسمية الثلاثة موسومة بـ `#[ignore]` مع تسجيل الانحراف بدلًا من إضعاف الفحص.
- **AEAD** — XChaCha20-Poly1305 وAES-256-GCM مع متجهات RFC 8439 وNIST GCM ومتجهات مستقلة مشتقة من OpenSSL؛ 12 اختبارًا في `libs/aether-crypto/src/aead.rs`.
- **الهوية والقدرات** — الهوية = SHA3-256(مفتاح ML-DSA العام) (`libs/aether-identity`)؛ حقوق القدرات والتفويض والإبطال مع اختبار عدم التصعيد (`libs/aether-capability`، أربعة اختبارات).
- **مخزن معنون بالمحتوى** — `libs/aether-store/src/lib.rs`؛ يتحقق `get` من التجزئة والحجم المعلن قبل إرجاع البيانات، مع خمسة اختبارات تغطي الكتل المفقودة والمقتطعة والتالفة.
- **مصافحة نقل UDP** — `libs/aether-transport`؛ مصافحة حقيقية بين طرفين باستخدام Kyber وDilithium عبر UDP على واجهة loopback تصل إلى حالة `Established` (`test_endpoint_handshake_over_udp`)، مع تأطير الحزم وقناة مشفّرة بـ XChaCha20-Poly1305.
- **جدول توجيه DHT** — `libs/aether-p2p/src/dht.rs`؛ 256 حاوية (bucket)، ومسافة XOR، و`find_closest`؛ ستة اختبارات. رسائل RPC الأساسية (Ping/Pong/FindNode) موجودة، لكن البحث عبر الشبكة داخل `find_peer` ما زال غير منفّذ.
- **بناء وفك حزم Onion** — `libs/aether-mesh/src/onion.rs`؛ اختبار حقيقي واحد. أما اكتشاف المسارات وتبادل مفاتيح الدوائر وإعادة التوجيه متعدد القفزات فغير منفّذة.
- **CRDT نصية وأشجار Merkle** — `libs/aether-sync`؛ إدراج وحذف نصي (اختبار واحد) وجذر/فرق Merkle فوق أوراق ديناميكية (تسعة اختبارات).
- **ترميز المحو (Erasure coding)** — `libs/aether-diststore/src/erasure.rs`؛ اختبار ذهاب وعودة للترميز وفك الترميز. أما المخزن الموزع نفسه فيرجع أخطاء صريحة، ولا يوجد توزيع للكتل على الأقران.
- **قاعدة بيانات محلية** — `libs/aether-db`؛ مخازن مفتاح/قيمة وقائمة انتظار ومستندات مبنية على `BTreeMap`.
- **بناء حتمي** — ملف تعريف الإصدار (release) يستخدم fat LTO ووحدة توليد كود واحدة و`panic = "abort"`؛ كل جداول التشفير مولّدة من صيغ رياضية.

## التثبيت

لا يوجد مثبّت أو حزمة جاهزة؛ المشروع مساحة عمل Cargo تُبنى من المصدر.

```sh
git clone https://github.com/Sifr-Dev/Aether.git
cd Aether
cargo build --workspace --locked
```

المتطلبات:

- Rust مستقر (stable) يدعم Edition 2024؛ CI يستخدم `stable` كما في `.github/workflows/ci.yml`.
- Linux على `x86_64` لاختبارات النقل، لأن `aether-syscall` يستدعي واجهات النظام مباشرة.
- لا توجد تبعيات خارجية في `Cargo.toml` بخلاف حزم مساحة العمل نفسها.

## البدء السريع

```sh
git clone https://github.com/Sifr-Dev/Aether.git
cd Aether
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
```

تُشغَّل الاختبارات بخيط واحد لأن عدة اختبارات تشفيرية حساسة للحالة والتوقيت بشكل مقصود.

متجهات المطابقة الرسمية خلف ميزة (feature) حتى لا تتمكن النسخ المنشورة من الوصول إلى نقاط الدخول الداخلية لمتجهات FIPS:

```sh
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

## الاستخدام

المكتبات مستهلكة عبر مسارات محلية داخل مساحة العمل. أضف ما تحتاجه إلى `Cargo.toml` في مشروعك:

```toml
[dependencies]
aether-hash = { path = "../Aether/libs/aether-hash" }
aether-identity = { path = "../Aether/libs/aether-identity" }
```

مثال: تجزئة رسالة وإنشاء هوية وتوقيعها والتحقق منها.

```rust
use aether_hash::sha3::sha3_256;
use aether_identity::IdentityBundle;

fn main() {
    let digest = sha3_256(b"aether");
    println!("first digest byte: {}", digest[0]);

    let alice = IdentityBundle::generate();
    let signature = alice.sign(b"hello");
    assert!(alice.verify(b"hello", &signature));
}
```

مثال: إنشاء قدرة وتفويضها دون تصعيد الحقوق.

```rust
use aether_capability::{Capability, CapabilityType};
use aether_identity::Identity;

let owner = Identity::from_bytes([1; 32]);
let reader = Identity::from_bytes([2; 32]);
let delegate = Identity::from_bytes([3; 32]);

let capability = Capability::new(reader, CapabilityType::Read, b"vault:notes", owner);
assert!(capability.check_access(CapabilityType::Read));
assert!(!capability.check_access(CapabilityType::Write));

let read_only = capability.delegate(delegate, 1 << 0);
assert!(read_only.is_some());
```

التفويض يقتصر على تقاطع الحقوق، ولا يمكن أن يمنح حقًا جديدًا.

مثال: تخزين كتلة والتحقق من سلامتها.

```rust
use aether_store::ContentStore;

let mut store = ContentStore::new();
let block = store.put(b"content addressed");
let bytes = store.get(&block).expect("intact block");
assert_eq!(bytes, b"content addressed");
```

## البنية والتنفيذ

```text
libs/aether-syscall   غلاف استدعاءات Linux الخام (getrandom، sockets، mmap)
libs/aether-hash      SHA-3 / SHAKE
libs/aether-crypto    ML-KEM-1024، ML-DSA-87، XChaCha20-Poly1305، AES-256-GCM
libs/aether-identity  الهوية والتوقيع
libs/aether-capability الحقوق والتفويض والإبطال
libs/aether-store     مخزن كتل معنون بالمحتوى
libs/aether-fs        خريطة أدلة
libs/aether-transport نقطة نهاية UDP، المصافحة، الحزم، القناة المشفّرة
libs/aether-relay     ترحيل تخزين وإعادة توجيه
libs/aether-p2p       جدول توجيه DHT والعقدة
libs/aether-mesh      حزم onion، جدول التوجيه، أنواع الدوائر
libs/aether-name      سجلات أسماء في الذاكرة
libs/aether-sync      CRDT نصي، شجرة Merkle، بروتوكول مزامنة
libs/aether-diststore ترميز المحو وواجهة المخزن الموزع
libs/aether-runtime   تحليل وحدات WASM (التنفيذ غير مدعوم)
libs/aether-compute   المهام، دفتر الرصيد، واجهة المجدوِل
libs/aether-db        مخازن KV وقائمة انتظار ومستندات
libs/aether-ui        أنواع المشهد/الودجات وواجهة المكوّن
libs/aether-net       محاكاة شبكة للاختبارات
apps/                 تسع حزم تطبيقات، كلها هياكل أولية حاليًا
```

سلسلة التبعيات تصاعدية بصرامة من الأسفل إلى الأعلى؛ ولا توجد تبعيات دائرية.

مسار التنفيذ النموذجي:

1. تستدعي `aether-syscall` النواة للحصول على عشوائية ومنافذ UDP ووقت.
2. تبني `aether-hash` و`aether-crypto` البدائيات التي تعتمد عليها الهوية والقدرات.
3. تستخدم `aether-store` التجزئة لعنونة الكتل والتحقق منها.
4. تؤمّن `aether-transport` قناة مشفّرة بعد مصافحة Kyber/Dilithium.
5. تبني `aether-p2p` و`aether-mesh` توجيهًا فوق القناة؛ وتبقى أجزاء كبيرة منها واجهات فقط.
6. تقدم `aether-db` و`aether-sync` و`aether-ui` طبقات الحالة والعرض، ومعظمها غير مكتمل.

## مرجع الإعدادات وواجهات API

### الإعدادات

| العنصر | القيمة | الملاحظة |
| --- | --- | --- |
| إصدار Rust | `stable` | CI في `.github/workflows/ci.yml` |
| Edition | 2024 | `Cargo.toml` |
| `test-vectors` | ميزة اختيارية في `aether-crypto` | تفتح نقاط دخول FIPS الداخلية لاختبارات المطابقة فقط |
| ملف تعريف release | `lto = "fat"`، `codegen-units = 1`، `opt-level = 3`، `panic = "abort"`، `strip = "symbols"` | بناء حتمي |
| `rust-toolchain.toml` | `nightly-2026-07-01` مع أهداف bare-metal | إرث من مرحلة سابقة؛ لا يستخدمه CI |

لا توجد ملفات إعداد وقت تشغيل؛ كل الضبط عبر `Cargo.toml` وملف تعريف البناء.

### واجهات API الأساسية

| الحزمة | الغرض | أهم الواجهات |
| --- | --- | --- |
| `aether-syscall` | استدعاءات Linux الخام | `linux::{socket, bind, recvfrom, sendto, getrandom, read, write, open, now_nanos, exit}`، `types::{Fd, SyscallError}` |
| `aether-hash` | SHA-3 / SHAKE | `sha3_256`, `sha3_512`, `shake128`, `shake256`, `Keccak` |
| `aether-crypto` | بدائيات ما بعد الكم وAEAD | `kyber::{keygen, encaps, decaps}`، `dilithium::{generate_keypair, sign, verify}`، `aead::{XChaCha20Poly1305, Aes256Gcm}`، `util::{ct_eq, fill_random}` |
| `aether-identity` | هوية من مفتاح عام | `Identity::{from_public_key, verify_identity}`، `IdentityBundle::{generate, sign, verify}` |
| `aether-capability` | حقوق وتفويض | `Capability::{new, check_access, delegate, revoke}`، `CapabilityType` |
| `aether-store` | كتل معنونة | `ContentStore::{put, get, verify}`، `BlockRef`، `StoreError` |
| `aether-fs` | خريطة أدلة | `Directory::{lookup, add_entry}` |
| `aether-transport` | UDP ومصافحة وقناة | `Endpoint::{new, connect, poll}`، `Handshake`، `Connection`، `PacketHeader`، `PeerAddr` |
| `aether-relay` | تخزين وإعادة توجيه | `StoreAndForward::{store, retrieve}`، `RelaySession` |
| `aether-p2p` | عقدة DHT | `P2PNode::{new, bootstrap, find_peer, connect, poll}`، `dht::RoutingTable::{insert, find_closest}`، `rpc::RpcMessage` |
| `aether-mesh` | حزم onion وتوجيه | `MeshNode::route_message`، `OnionPacket::{build, peel}`، `routing::RoutingTable` |
| `aether-name` | أسماء في الذاكرة | `NameResolver::{resolve, register}`، `NameRecord` |
| `aether-sync` | CRDT وMerkle | `TextCrdt::{insert, delete, get_text}`، `MerkleTree::{insert, root_hash, diff}` |
| `aether-diststore` | ترميز المحو | `erasure::{encode, decode}`، `StoragePolicy`؛ `DistributedStore` يرجع أخطاء صريحة |
| `aether-runtime` | WASM | `WasmModule::{parse, compile}`، `Instance::call` |
| `aether-compute` | مهام ورصيد | `Job`، `ComputeNode`، `credit::CreditLedger` |
| `aether-db` | تخزين محلي | `KvStore`، `MessageQueue`، `DocumentStore`، `Database` |
| `aether-ui` | أنواع واجهة | `Scene`، `widgets::{Button, TextInput, ScrollView}`، `Font::measure` |
| `aether-net` | محاكاة الشبكة | `NetworkSimulation`، `ChaosConfig` |

## الاختبارات والتحقق

شغّلت الأوامر التالية على جهازي (Ryzen 7 7435HS، Linux، Rust 1.100.0):

```sh
cargo build --workspace --locked
cargo test --workspace --locked -- --test-threads=1
cargo test -p aether-crypto --locked --features test-vectors -- --test-threads=1
```

النتائج:

- `cargo build --workspace --locked` ينتهي بالرمز 0 (أربعة تحذيرات في بيانات الحزم عن تبعيات غير مستخدمة؛ لا أخطاء).
- `cargo test --workspace --locked` ← **64 ناجحًا، 0 فاشل، 0 متجاهل**: التشفير 27، التزامن 10، P2P 6، التجزئة 5، المخزن 5، القدرات 4، وقت التشغيل 4، المخزن الموزع 1، الشبكة المتداخلة 1، النقل 1.
- `cargo test -p aether-crypto --features test-vectors` ← 27 اختبار وحدة + اختبارَي ML-DSA (متجه توليد مفاتيح رسمي واحد وذهاب وعودة داخلي واحد) + أربعة متجهات ML-KEM ناجحة، مع **تجاهل ثلاثة فحوص توقيع/تحقق ML-DSA** بسبب عدم المطابقة المسجّل.

لا توجد مجموعة قياس أداء (benchmark)، لذلك لا تُقدَّم أي ادعاءات أداء.

## استكشاف الأخطاء وإصلاحها

### فشل اختبارات التشفير عند تشغيلها بالتوازي

شغّل دائمًا:

```sh
cargo test --workspace --locked -- --test-threads=1
```

عدة اختبارات تفترض حالة مشتركة أو توقيتًا محددًا، والتوازي قد يجعلها متقلبة.

### فشل `test_endpoint_handshake_over_udp` أو تعذّر ربط المنفذ

الاختبار يحجز المنفذين `51000` و`51001` على واجهة loopback. أوقف أي عملية تستخدمهما، أو أعد تشغيل الاختبار بعد تحريرهما. كما يجب أن تسمح بيئة التشغيل باستدعاءات socket وUDP.

### `--locked` يرفض البناء

يعني أن `Cargo.lock` لا يطابق `Cargo.toml`. استخدم البناء دون `--locked` لتحديث القفل، ثم أعد الالتزام به. لا تُعدّل القفل يدويًا.

### يحاول Cargo تنزيل toolchain ليلية

ملف `rust-toolchain.toml` ما زال يطلب `nightly-2026-07-01` مع أهداف bare-metal، بينما README وCI يستخدمان `stable`. إذا كان rustup مثبتًا فسيحترم الملف. استخدم `cargo +stable` أو عدّل الملف محليًا؛ لا حاجة إلى ليلية لبناء مساحة العمل على Linux.

### اختبارات ML-DSA الرسمية متجاهلة

هذا مقصود ومسجّل في `libs/aether-crypto/tests/vectors/PROVENANCE.md`: توليد المفاتيح مطابق، لكن التوقيع والتحقق لا يطابقان FIPS 204 بعد. لا تُعتبر تجاهلًا عابرًا ولا تُستخدم كدليل نجاح.

### تحذيرات تبعيات غير مستخدمة

أربعة تحذيرات في بيانات `apps/` عن تبعيات معلنة دون استخدام. لا تؤثر في البناء، وتُنظَّف عند اكتمال التطبيقات.

### بناء لأهداف bare-metal

المكتبات `no_std` لكنها تعتمد على `alloc` وعلى استدعاءات Linux في `aether-syscall`. بناء هدف مثل `x86_64-unknown-none` يتطلب توفير مُخصِّص ذاكرة (allocator) ونقطة دخول وطبقة استدعاءات بديلة؛ هذا ليس جاهزًا بعد.

## القيود

- **توقيع/تحقق ML-DSA لا يطابق FIPS 204 بعد.** اختبارات الذهاب والعودة الداخلية تنجح؛ متجهات sigGen/sigVer الرسمية متجاهلة، واستيراد توقيع رسمي لا يتحقق. لا تستخدم هذا لادعاءات أمان التوقيع.
- **لا توجد شبكة متداخلة حقيقية:** بحث DHT عبر الشبكة، واكتشاف المسارات، واختراق NAT، والدوائر متعددة القفزات، ومفاتيح مسار onion كلها هياكل أولية. `route_message` يستخدم قفزة واحدة (single-hop) بمفتاح صفري.
- **دليل النقل محلي فقط:** اختبار المصافحة يعمل عبر UDP على loopback. لا يوجد تحقق عبر الإنترنت أو NAT أو شبكة معطوبة.
- **لا استمرارية:** مخزن المحتوى وقاعدة البيانات في الذاكرة؛ `put`/`get` موثّقان، ولا تصمد البيانات بعد انتهاء العملية.
- **التخزين الموزع غير منفّذ:** `put` و`get` و`repair` ترجع أخطاء صريحة؛ الحقيقي هو ترميز المحو وفكّه فقط.
- **لا تنفيذ WASM:** وقت التشغيل يحلل ترويسة الوحدة ويرجع `UnsupportedExecution` عند الترجمة أو الإنشاء أو الاستدعاء.
- **لا واجهة ولا تطبيقات:** المكوّن والخط وتخطيط النص هياكل أولية؛ كل تطبيقات `apps/` التسعة تطبع سطرًا مؤقتًا نائبًا.
- **الترحيل (relay):** التخزين وإعادة التوجيه يعملان في الذاكرة فقط، دون استمرارية بعد انتهاء العملية.
- **الأسماء:** السجلات في الذاكرة، والتوقيع المخزّن في `NameRecord` صفري ولا يتحقق منه `resolve`.

## ما لا يفعله

لا يعمل Aether على شبكات حقيقية، ولا يحفظ مخازنه بعد انتهاء العملية، ولا ينفّذ WebAssembly، ولا ينفّذ شبكة متداخلة أو توزيعًا للكتل، ولا يقدم واجهة أو تطبيقات. وتوقيعه والتحقق منه بـ ML-DSA لا يطابقان FIPS 204. الحدود أدناه هي نطاق النموذج الأولي.

## الترخيص

MIT — راجع `LICENSE`.

## روابط إنجليزية

- [README (English)](README.md)
- [Engineering rules](rules.md)
- [Project plan](PLAN.md)
- [Agent context](AGENTS.md)
- [NIST fixture provenance](libs/aether-crypto/tests/vectors/PROVENANCE.md)

---

المؤلف: Mohamed Salahy

</div>
