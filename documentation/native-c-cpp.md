# Native C11 and C++20 Components

**Status:** Implemented, standalone utilities; not consensus-critical.
**Copyright:** C-2026

## C11: bounded byte and arithmetic helpers

`native/c/ahm_bytes.h` and `ahm_bytes.c` provide:
- lowercase hexadecimal encoding with output-capacity checks;
- checked unsigned 64-bit addition that reports overflow;
- null-pointer and length validation.

The module is intentionally not a cryptographic implementation and is not yet linked into Rust. SHA-256 and signature verification remain in the Rust cryptographic stack.

Build and test:

```sh
cc -std=c11 -Wall -Wextra -Wpedantic -Werror -I native/c native/c/ahm_bytes.c native/c/test_ahm_bytes.c -o /tmp/ahm-c-test
/tmp/ahm-c-test
```

## C++20: operational latency summary

`native/cpp/telemetry.hpp` and `telemetry.cpp` provide a small in-process summary for observed latency samples: count, minimum, maximum, and arithmetic mean. It is for diagnostics only. It must never influence transaction validity, balances, block production, fork choice, or consensus.

Build and test:

```sh
g++ -std=c++20 -Wall -Wextra -Wpedantic -Werror -I native/cpp native/cpp/telemetry.cpp native/cpp/test_telemetry.cpp -o /tmp/ahm-cpp-test
/tmp/ahm-cpp-test
```

## Safety boundary

These modules have standalone tests and CI compilation. They are not yet exposed through Rust FFI; that integration should happen only after profiling demonstrates a real bottleneck and an audited interface is designed. The C and C++ code does not create a full node, network, miner, or production feature by itself.
