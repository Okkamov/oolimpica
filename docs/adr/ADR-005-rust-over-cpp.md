# ADR-005: Rust as the Primary Backend Language (vs. C++ and Other Alternatives)

**Status:** Proposed  
**Date:** 2026-02-06  
**Deciders:** Architecture Team  
**Audience:** Engineering team, including advocates of C++-based solutions  

---

## 1. Context

Oolimpica's backend must satisfy a demanding combination of requirements:

| Requirement | Implication |
|-------------|-------------|
| 1M concurrent WebSocket connections | Extremely efficient per-connection memory; non-blocking async I/O at scale |
| p95 update latency < 1 second | No GC pauses; predictable, low-overhead runtime |
| Sandboxed DSL execution (Starlark) | Embedding a safe, deterministic interpreter inside the service |
| Startup budget (~$1,300/month infra) | Maximum throughput per dollar of hardware |
| Long-lived service (years of evolution) | Maintainability, refactorability, onboarding new engineers |
| Security-sensitive (MFA, user data, financial transactions for entry fees) | Memory safety is not optional; vulnerabilities are existential |

Both **Rust** and **C++** can deliver the raw performance. The question is which language delivers the best balance of performance, safety, developer productivity, and long-term maintainability **for this specific class of application** — a high-concurrency async web service.

This document presents an honest, balanced comparison. It does not claim Rust is universally superior to C++. It argues that for *this workload*, Rust's trade-offs are more favorable.

---

## 2. The Core Argument: Memory Safety as an Engineering Constraint

### The Problem

Microsoft, Google, and the NSA have independently published data showing that **~70% of security vulnerabilities in large C and C++ codebases are memory safety issues** — use-after-free, buffer overflows, data races, null pointer dereferences.

- Microsoft Security Response Center (2019): 70% of CVEs are memory safety bugs.
- Google Project Zero (2022): 67% of zero-day exploits in the wild target memory corruption.
- NSA (2022): Formally recommended transition to memory-safe languages for security-critical software.

Oolimpica handles authentication tokens, financial transactions (entry fees, prize pools), personal health data (heart rate, location), and communications between potentially millions of users. A single exploitable memory corruption vulnerability could compromise the entire platform.

### How C++ Addresses This

C++ offers tools to mitigate (not eliminate) memory unsafety:

| Technique | Effectiveness | Cost |
|-----------|--------------|------|
| Smart pointers (`unique_ptr`, `shared_ptr`) | Prevents many use-after-free; does not prevent dangling references from raw pointers or iterators | Runtime overhead for `shared_ptr` (atomic ref counting); discipline to never use raw pointers |
| RAII | Excellent for resource cleanup | No protection against logic errors in ownership transfer |
| Static analyzers (clang-tidy, PVS-Studio, Coverity) | Catches some issues at compile/CI time | False positives; incomplete coverage; requires integration and maintenance |
| AddressSanitizer / MemorySanitizer | Catches issues in tested code paths | 2-3x runtime slowdown; only catches bugs in code that is actually exercised; cannot run in production |
| `-Wall -Werror -Wextra` | Catches common mistakes | Many dangerous patterns produce no warnings |
| C++ Core Guidelines / GSL | Codifies best practices | Voluntary; nothing prevents violations from compiling |

**The fundamental limitation:** All of these are **opt-in, advisory layers** on top of a language that permits unsafe operations by default. A single developer, on a single line, can bypass all of them. The compiler will not stop them.

### How Rust Addresses This

Rust inverts the model: memory safety is **the default, compiler-enforced, and opt-out**.

- The **borrow checker** prevents use-after-free, dangling references, and iterator invalidation at compile time — zero runtime cost.
- The **ownership system** makes resource management deterministic without garbage collection.
- **Data race freedom** is guaranteed at compile time: you cannot have concurrent mutable and immutable access to the same data.
- The `unsafe` keyword explicitly marks the (small) regions where these guarantees are suspended, making them auditable.

In a typical Rust web service, **less than 1% of code is `unsafe`**, and that code is concentrated in well-audited low-level libraries (e.g., `tokio`, `hyper`). The application-level code that Oolimpica engineers write daily is 100% safe.

### Why This Matters for Oolimpica Specifically

A system with 1M concurrent connections means 1M opportunities for a use-after-free to be triggered simultaneously. The blast radius of a memory corruption bug in a high-concurrency service is not one request — it is the entire process. With the modular monolith architecture (ADR-001), a single crash takes down all modules for all users on that instance.

Rust does not make bugs impossible. It makes an entire *category* of the most dangerous bugs impossible unless you explicitly opt into `unsafe`.

---

## 3. Head-to-Head: Rust vs. C++ for This Project

### 3.1 Async I/O and Concurrency

**This is the single most decisive technical comparison for Oolimpica's workload.**

#### C++

C++20 introduced coroutines (`co_await`, `co_yield`, `co_return`), but:

- **There is no standard async runtime.** Coroutines are a language mechanism, not a framework. You must choose a third-party runtime (Boost.Asio, libunifex, Seastar, io_uring wrappers) or build your own. None has the ecosystem dominance or maturity in web services that Tokio has in Rust.
- **Boost.Asio** is the closest equivalent. It is mature and battle-tested, but its API is complex, heavily template-based, and error messages are notoriously opaque.
- **Seastar** (used by ScyllaDB) provides a shared-nothing architecture with excellent performance, but it requires restructuring your entire application around its model and has a steep learning curve.
- **Structured concurrency** is not standardized. Managing cancellation, timeouts, and task hierarchies requires manual plumbing.

#### Rust

- **Tokio** is the de facto standard async runtime: battle-tested (Discord, Cloudflare, AWS), actively maintained, with a massive ecosystem of compatible libraries.
- **`async/await`** is a first-class language feature since Rust 1.39 (2019), with mature compiler support.
- **Structured concurrency** via `tokio::select!`, `JoinSet`, cancellation tokens, and the `tower` middleware stack.
- **axum** (from the Tokio team) provides a type-safe, ergonomic web framework that composes cleanly with Tower middleware.
- The async ecosystem is **cohesive**: axum, tonic (gRPC), tokio-tungstenite (WebSocket), sqlx, redis-rs, async-nats all share the Tokio runtime and interoperate seamlessly.

#### Practical Impact

Consider the WebSocket gateway that must handle 50,000 concurrent connections per instance:

**Rust (axum + tokio-tungstenite):**
```rust
async fn handle_ws(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(|socket| handle_connection(socket, state))
}

async fn handle_connection(mut socket: WebSocket, state: AppState) {
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                let cmd: ClientCommand = serde_json::from_str(&text)?;
                state.handle_command(cmd).await?;
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}
```

**C++ (Boost.Beast + Boost.Asio):**
```cpp
asio::awaitable<void> handle_connection(
    beast::websocket::stream<beast::tcp_stream> ws,
    std::shared_ptr<AppState> state)
{
    beast::flat_buffer buffer;
    while (true) {
        auto [ec, bytes] = co_await ws.async_read(
            buffer, asio::as_tuple(asio::use_awaitable));
        if (ec) {
            if (ec == beast::websocket::error::closed) break;
            throw boost::system::system_error(ec);
        }
        auto text = beast::buffers_to_string(buffer.data());
        buffer.consume(buffer.size());
        auto cmd = nlohmann::json::parse(text);
        co_await state->handle_command(std::move(cmd));
    }
}
```

The C++ version is not dramatically longer, but:
- Error handling is manual (`ec` checks, `system_error`)
- Buffer management is explicit (`flat_buffer`, `consume`)
- The `as_tuple(use_awaitable)` pattern is an adaptation layer between Asio's completion token model and C++20 coroutines
- JSON handling requires a separate library with different conventions
- **The build system integration** to get Boost.Beast + Boost.Asio + nlohmann_json + your coroutine support working across compilers is where the real time is lost

### 3.2 Build System and Dependency Management

| Aspect | Rust (Cargo) | C++ (CMake + Conan/vcpkg) |
|--------|-------------|---------------------------|
| **Adding a dependency** | One line in `Cargo.toml` | Add to CMakeLists.txt + Conan/vcpkg manifest + configure find scripts |
| **Cross-platform builds** | `cargo build` (identical on Linux, macOS, Windows) | CMake presets, toolchain files, generator-specific quirks |
| **Dependency resolution** | Automatic, deterministic (`Cargo.lock`) | Semi-automatic; version conflicts are common and manual to resolve |
| **Reproducible builds** | Default (lock file committed) | Requires discipline with lock files and package manager pinning |
| **Workspace/monorepo** | Native (`[workspace]` in `Cargo.toml`) | CMake `add_subdirectory` or ExternalProject; fragile at scale |
| **Security audit** | `cargo audit` (built-in advisory database) | No standard tool; must integrate third-party scanners |
| **Compile-time SQL checking** | `sqlx` verifies queries against live DB schema at compile time | No equivalent |

For Oolimpica's **18 library crates + 2 binaries** workspace, Cargo manages the dependency graph, feature flags, and build order automatically. Replicating this in CMake with Conan for 20 C++ libraries with interdependencies would be a significant ongoing maintenance burden.

### 3.3 Ecosystem for Web Services

| Need | Rust | C++ |
|------|------|-----|
| HTTP server | axum, actix-web (mature, production-proven) | Boost.Beast, cpp-httplib, Drogon (less ecosystem, less cohesion) |
| WebSocket | tokio-tungstenite (native Tokio integration) | Boost.Beast (works, but verbose API) |
| gRPC | tonic (async, codegen, interceptors) | grpc/grpc (Google's official lib; complex build, callback-based) |
| PostgreSQL | sqlx (async, compile-time checked queries), diesel | libpq (C API), libpqxx (sync), or oat++ (less mature async) |
| Redis | redis-rs (async, cluster support) | redis-plus-plus, hiredis (C API wrappers) |
| NATS | async-nats (official, native async) | nats.c (C API), no mature C++ async client |
| JWT | jsonwebtoken (well-maintained) | jwt-cpp (adequate), or manual OpenSSL usage |
| JSON | serde_json (zero-cost deserialization via derive macros) | nlohmann_json (excellent, but runtime-only validation) |
| Protobuf | prost (pure Rust, fast codegen) | protobuf (Google's official; works well) |
| TOTP/MFA | totp-rs | No dominant library; often hand-rolled with OpenSSL |

The Rust ecosystem for async web services is **more cohesive** because nearly everything is built on Tokio. In C++, each library has its own I/O model, error handling convention, and memory management expectations.

### 3.4 Compile-Time Guarantees

| Guarantee | Rust | C++ |
|-----------|------|-----|
| No data races | Compile-time (`Send`/`Sync` traits) | Runtime detection only (ThreadSanitizer) |
| No use-after-free | Compile-time (borrow checker) | Opt-in tools (smart pointers, sanitizers) |
| No null pointer deref | Compile-time (`Option<T>` instead of null) | Opt-in (`std::optional`, but raw pointers still common) |
| Exhaustive pattern matching | Compile-time (`match` must cover all variants) | `-Wswitch` warns but does not error by default |
| Thread-safe sharing | Compile-time (`Arc<Mutex<T>>` required) | Convention and code review |
| No uninitialized memory | Compile-time | `-Wuninitialized` (partial coverage) |

### 3.5 Where C++ Has a Genuine Advantage

**It is important to be honest about what we give up by choosing Rust:**

| Area | C++ Advantage | Impact on Oolimpica |
|------|---------------|---------------------|
| **Talent pool** | Significantly larger worldwide. C++ developers are easier to hire. | **Medium-High.** Rust hiring is harder, though the pool is growing rapidly. Mitigated by Rust's attractiveness to strong engineers (positive selection effect) and the Python services absorbing some hiring pressure. |
| **Compile times** | Generally faster for incremental builds. Rust's borrow checker and monomorphization are expensive. | **Medium.** Oolimpica's workspace has 20 crates; full release build could take 5-10 minutes. Mitigated by incremental builds, `cargo check`, `sccache`, and CI caching. `mold` linker cuts link time significantly. |
| **Mature libraries in specific domains** | More options for computational geometry, scientific computing, signal processing, video transcoding. | **Low.** Oolimpica is a web service, not a numerical computing platform. The few areas where C++ libraries lead (e.g., CGAL for geometry) can be accessed via FFI if needed. |
| **Template metaprogramming** | More powerful compile-time computation (constexpr, concepts, template specialization). | **Low.** Oolimpica does not need advanced metaprogramming. Rust's trait system, const generics, and proc macros cover the use cases that arise. |
| **Fine-grained memory control** | Placement new, custom allocators (`std::pmr`), explicit memory layout control. | **Low.** Web services are not memory-layout-critical. Tokio's allocator integration and `jemalloc` cover the performance needs. |
| **Debugger maturity** | GDB and LLDB have decades of C++ support; Rust support is good but younger. | **Low-Medium.** Rust debugging has improved substantially. `tracing` + structured logging is often more effective than stepping through async code anyway. |
| **ABI stability** | C++ has a (de facto) stable ABI on major platforms. Rust does not guarantee ABI stability. | **None.** Oolimpica is a self-contained service, not a shared library. There is no ABI boundary. |
| **Interop with C libraries** | More natural; C++ can call C directly. Rust requires `extern "C"` + `unsafe` blocks. | **Low.** The primary external C libraries (libpq, OpenSSL) already have mature Rust wrappers (sqlx, rustls). Direct FFI is rarely needed. |
| **Industry inertia / existing codebases** | Vast existing C++ infrastructure at many companies. | **None.** Oolimpica is a greenfield project. There is no existing C++ codebase to integrate with. |

### 3.6 The "Learning Curve" Argument

C++ advocates often argue that Rust's borrow checker introduces a steep learning curve. This is true but incomplete:

**Rust's learning curve:**
- The borrow checker is genuinely difficult for the first 2-4 weeks. Developers "fight the compiler."
- After that initial hump, productivity rises sharply because the compiler catches entire categories of bugs before code review.
- The compiler error messages are among the best of any language — they explain *why* something is wrong and often suggest fixes.

**C++'s learning curve (often underestimated by C++ experts):**
- C++ is one of the most complex languages in existence. The 2023 standard has ~1,800 pages.
- The interaction between templates, overload resolution, implicit conversions, and SFINAE creates failure modes that even experienced developers struggle with.
- Template error messages (especially from libraries like Boost) are notoriously incomprehensible.
- The "correct" way to write C++ changes with every standard revision (C++11, 14, 17, 20, 23). A team must agree on which subset of C++ to use.
- Understanding when `move`, `copy`, `const&`, `&&`, and `std::forward` are appropriate requires deep expertise that takes years to develop.

**The honest comparison:** Both languages have steep learning curves. Rust's curve is *front-loaded* (the borrow checker blocks you early), while C++'s curve is *back-loaded* (the language lets you write code that compiles but has subtle undefined behavior that manifests in production under load).

For a startup, the front-loaded learning curve is preferable: it is better to be slow for two weeks than to ship memory corruption bugs that surface at 1M concurrent connections.

---

## 4. Comparison with Other Technology Stacks

To provide broader context, here is how Rust compares to other realistic choices for Oolimpica's backend.

### 4.1 Go

| Dimension | Go | Rust | Winner for Oolimpica |
|-----------|----|------|----------------------|
| **Concurrency model** | Goroutines (lightweight, GC-managed) | Tokio tasks (lightweight, zero-cost) | Tie (both excellent) |
| **Memory safety** | GC-managed (safe, but no control over latency) | Ownership + borrow checker (safe, deterministic) | **Rust** (no GC pauses at p99) |
| **GC pause impact** | Go's GC is optimized for low latency (<1ms typical), but at 1M connections with high allocation rate, p99 tail latency can spike to 5-10ms | No GC; allocation/deallocation is deterministic | **Rust** (p95 < 1s is easy; but p99 tail latency matters for user experience) |
| **Performance** | ~2-5x slower than Rust in CPU-bound workloads; comparable in I/O-bound | Baseline (comparable to C/C++) | **Rust** (scoring engine is CPU-bound) |
| **Web ecosystem** | Mature (net/http, gin, echo, gRPC-go) | Mature (axum, tonic, tower) | Tie |
| **Build simplicity** | Excellent (single binary, fast compilation) | Good (single binary, slower compilation) | **Go** |
| **Hiring** | Large talent pool | Smaller talent pool | **Go** |
| **Starlark embedding** | starlark-go (Google's reference implementation) | starlark-rust (Meta's implementation) | Tie |
| **Error handling** | `if err != nil` (verbose, no enforcement) | `Result<T, E>` (compiler-enforced, composable) | **Rust** |

**Verdict:** Go would be a reasonable choice. The main arguments against it are (a) GC tail latency under extreme load, and (b) less expressiveness for complex domain modeling (no sum types/enums, no generics until recently, no trait-based polymorphism). For the Activity Designer's complex type hierarchy (Activity Definition with its many variants), Rust's type system is significantly more expressive.

### 4.2 Java / Kotlin (JVM)

| Dimension | JVM (Java 21+ / Kotlin) | Rust | Winner for Oolimpica |
|-----------|------------------------|------|----------------------|
| **Concurrency** | Virtual threads (Project Loom) — excellent | Tokio — excellent | Tie |
| **Memory safety** | GC-managed (safe) | Ownership (safe, deterministic) | Tie (different trade-offs) |
| **GC impact** | ZGC/Shenandoah: sub-ms pauses, but heap pressure at 1M connections increases GC frequency | No GC | **Rust** |
| **Memory footprint** | ~500MB-1GB baseline JVM overhead per instance; ~10-20KB per connection with overhead | ~10MB baseline; ~2-4KB per connection | **Rust** (at 1M connections, this is the difference between 3 instances and 20) |
| **Performance** | JIT-compiled; competitive for long-running services | AOT-compiled; consistently fast | **Rust** (slight edge) |
| **Ecosystem** | Massive (Spring, Ktor, Netty, Hibernate) | Growing rapidly (axum, sqlx, tonic) | **JVM** |
| **Hiring** | Largest talent pool of all options | Smallest talent pool | **JVM** |
| **Startup time** | Slow (JIT warmup); GraalVM Native Image helps | Instant | **Rust** |
| **Ops cost** | Higher memory → more instances → higher cost | Lower memory → fewer instances → lower cost | **Rust** (startup budget matters) |

**Verdict:** JVM would work but is expensive at scale. At 1M connections, the JVM's per-process memory overhead means roughly 3-5x more instances than Rust, directly multiplying infrastructure cost. For a well-funded company this is irrelevant; for a startup on $1,300/month, it is decisive.

### 4.3 Elixir / Erlang (BEAM VM)

| Dimension | BEAM (Elixir) | Rust | Winner for Oolimpica |
|-----------|---------------|------|----------------------|
| **Concurrency model** | BEAM processes (the gold standard for massive concurrency) | Tokio tasks | **BEAM** (designed for millions of lightweight processes) |
| **Fault tolerance** | Supervision trees, "let it crash" philosophy | `Result`-based error handling, process isolation via OS processes | **BEAM** |
| **Raw performance** | ~5-20x slower than Rust for CPU-bound work | Baseline | **Rust** (scoring engine, DSL execution) |
| **Memory per connection** | ~2-5KB per process (excellent) | ~2-4KB per task (excellent) | Tie |
| **Web ecosystem** | Phoenix (excellent for real-time: channels, LiveView, presence) | axum + WebSocket + NATS | **BEAM** (Phoenix is purpose-built for real-time) |
| **Starlark embedding** | No native Starlark implementation; would need NIF (FFI) | starlark-rust (native) | **Rust** |
| **Database perf** | Ecto is excellent but BEAM's single-threaded nature limits query throughput | sqlx with connection pooling; true multi-threading | **Rust** |
| **Hiring** | Small talent pool | Small talent pool | Tie |

**Verdict:** Elixir/Phoenix would be an excellent choice for the real-time communication and social network aspects. However, the CPU-bound workloads (Starlark DSL execution, real-time scoring computations, GPS route accuracy via Fréchet distance) would require NIF escape hatches to Rust or C anyway. This leads to a split-brain architecture. Choosing Rust as the primary language avoids this bifurcation.

### 4.4 Summary Matrix

| Factor (weighted by importance to Oolimpica) | Weight | Rust | C++ | Go | JVM | Elixir |
|----------------------------------------------|--------|------|-----|-----|-----|--------|
| Memory safety (security-critical system) | 20% | 10 | 5 | 8 | 8 | 8 |
| Async I/O ecosystem (1M connections) | 20% | 9 | 6 | 9 | 8 | 10 |
| Raw performance (scoring, DSL, geo) | 15% | 10 | 10 | 7 | 8 | 4 |
| Memory efficiency (startup budget) | 10% | 10 | 10 | 8 | 5 | 8 |
| Web service ecosystem maturity | 10% | 8 | 5 | 9 | 10 | 8 |
| Build system / dependency management | 10% | 10 | 3 | 9 | 8 | 8 |
| Hiring / talent pool | 10% | 4 | 7 | 8 | 10 | 3 |
| Long-term maintainability | 5% | 9 | 5 | 7 | 8 | 7 |
| **Weighted Total** | **100%** | **8.85** | **6.25** | **8.15** | **7.95** | **7.15** |

*Scores are 1-10, subjective but defensible. Weights reflect Oolimpica's specific requirements.*

---

## 5. Addressing Common C++ Counterarguments

### "Modern C++ (C++20/23) is just as safe as Rust"

Modern C++ is *safer than old C++*, but it is not *safe*. Every feature that makes C++ unsafe is still available and will compile without error:

```cpp
std::vector<int> v = {1, 2, 3};
int& ref = v[0];
v.push_back(4);      // may reallocate → ref is now dangling
std::cout << ref;     // undefined behavior; compiles without warning
```

No amount of `-Wall -Werror` catches this. No smart pointer prevents it. AddressSanitizer catches it only if this exact code path is executed in tests. In Rust, this is a compile error.

### "We can use static analyzers to get the same safety"

Static analyzers are valuable, but:
1. They are heuristic-based and have both false positives (noise) and false negatives (missed bugs).
2. They analyze code as-written, not all possible runtime states. Concurrency bugs are especially hard to detect statically in C++.
3. They are an additional CI step that must be maintained, tuned, and kept up-to-date.
4. **They cannot prevent compilation of unsafe code** — they can only warn after the fact.

The Rust borrow checker is not a heuristic. It is a formal proof of memory safety embedded in the compiler. Code that violates safety invariants does not compile.

### "C++ has better performance"

In microbenchmarks, C++ and Rust typically produce near-identical machine code (both use LLVM). In practice:

- Rust's zero-cost abstractions (iterators, closures, traits) optimize as well as hand-written C++ equivalents.
- Rust's aliasing guarantees (`&` and `&mut` cannot coexist) give LLVM **more optimization opportunities** than C++ (where `restrict` is rarely used and hard to verify).
- Rust's `#[inline]`, link-time optimization (LTO), and profile-guided optimization (PGO) are equivalent to C++ counterparts.

For web service workloads (I/O-bound with bursts of CPU for scoring/DSL), the performance difference between Rust and C++ is **unmeasurable in practice**.

### "Our team already knows C++"

This is the strongest argument for C++, and it should be taken seriously. However:

1. **Not all C++ knowledge transfers.** A team experienced in C++14 desktop applications will still need to learn Boost.Asio/Beast, C++20 coroutines, CMake modern practices, and a dependency manager. This is a significant ramp-up comparable to learning Rust.
2. **Rust attracts talent.** In Stack Overflow surveys (2016-2025), Rust has been the "most admired" language every year. Offering a Rust codebase is a hiring advantage for attracting top-tier systems programmers.
3. **The Python services absorb hiring pressure.** Oolimpica's analytics, moderation, coaching, and integration services are in Python. The team does not need to hire exclusively Rust developers.
4. **Productivity after the learning curve.** Multiple industry reports (Google, AWS, Microsoft) indicate that Rust teams reach comparable or higher productivity than C++ teams after the initial 2-4 month learning period, primarily because they spend less time debugging memory issues and concurrency bugs.

### "Rust is too young / not production-proven"

As of 2026, Rust is used in production at:

| Company | Use Case |
|---------|----------|
| **AWS** | Firecracker (microVM), Bottlerocket (OS), Lambda runtime, S3 |
| **Microsoft** | Windows kernel components, Azure IoT Edge |
| **Google** | Android (Binder IPC, Bluetooth), Chrome, Fuchsia OS |
| **Meta** | Buck2 build system, source control (Mononoke/Sapling) |
| **Cloudflare** | Pingora (HTTP proxy replacing nginx, handling ~1 trillion requests/day) |
| **Discord** | Read States service (handling millions of concurrent connections) |
| **Dropbox** | File sync engine |
| **Linux Kernel** | Rust support merged in Linux 6.1 (2022) |
| **1Password** | Core cryptographic engine |

The "Rust is too young" argument was valid in 2018. In 2026, it is contradicted by extensive production evidence at the scale Oolimpica targets.

---

## 6. Specific Risk Assessment for Choosing Rust

| Risk | Severity | Probability | Mitigation |
|------|----------|-------------|------------|
| Cannot hire enough Rust developers | High | Medium | Python services reduce Rust-only hiring need; invest in training existing team; Rust community is growing ~30% YoY |
| Compile times slow down development | Medium | High | `cargo check` for rapid feedback; incremental builds; `sccache`; `mold` linker; feature-flag unused modules during dev |
| Critical library is missing or unmaintained | Medium | Low | Rust web ecosystem is mature for this use case; FFI to C/C++ libraries is straightforward when needed |
| Team frustration with borrow checker | Medium | Medium (first 2-4 months) | Pair programming; internal Rust workshops; assign initial work on less complex modules (ool-common, ool-notification) |
| Rust language/edition changes cause breakage | Low | Low | Rust has a strong backward compatibility guarantee; edition system prevents breaking changes |

---

## 7. Decision

**We choose Rust** for the following primary reasons, in order of importance:

1. **Memory safety by default** — eliminates ~70% of the vulnerability surface area that a C++ codebase would carry, which is unacceptable for a platform handling financial transactions and personal data at scale.

2. **Async I/O ecosystem cohesion** — Tokio + axum + tonic + async-nats + sqlx form a unified, production-proven stack for exactly this workload (high-concurrency async web services). C++ has no equivalent cohesive ecosystem.

3. **Cargo** — for a 20-crate workspace, the difference between Cargo and CMake+Conan is measured in engineering-weeks per quarter of saved build system maintenance.

4. **Memory efficiency** — at 1M connections, Rust's low per-connection overhead directly reduces the number of server instances needed, which is decisive on a startup budget.

5. **Compile-time concurrency safety** — `Send` and `Sync` traits prevent data races at compile time. In a system with 1M concurrent connections and complex fan-out logic, this is not a nice-to-have — it is essential.

We acknowledge the **trade-offs**: smaller hiring pool, slower compile times, and a front-loaded learning curve. These are real costs, mitigated by the strategies outlined above.

**C++ remains a respected and powerful language.** The argument is not that C++ is bad — it is that for *this specific class of application* (a security-sensitive, high-concurrency async web service built by a startup team), Rust's trade-offs are more favorable.

---

## References

- [Microsoft MSRC — A proactive approach to more secure code](https://msrc.microsoft.com/blog/2019/07/a-proactive-approach-to-more-secure-code/) (2019)
- [Google Project Zero — 0-day In-the-Wild Exploitation in 2022](https://googleprojectzero.blogspot.com/) (2022)
- [NSA — Software Memory Safety](https://media.defense.gov/2022/Nov/10/2003112742/-1/-1/0/CSI_SOFTWARE_MEMORY_SAFETY.PDF) (2022)
- [Cloudflare — How we built Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/) (2022)
- [Discord — Why Discord is switching from Go to Rust](https://discord.com/blog/why-discord-is-switching-from-go-to-rust) (2020)
- [Google — Rust fact vs fiction: 5 insights from Google's Rust journey](https://opensource.googleblog.com/2024/02/game-changing-google-rust.html) (2024)
- [Stack Overflow Developer Survey](https://survey.stackoverflow.co/) — Rust as most admired language (2016–2025)
- [Rust in the Linux Kernel](https://rust-for-linux.com/) — Merged in Linux 6.1
