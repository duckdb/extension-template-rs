.PHONY: clean clean_all

PROJ_DIR := $(dir $(abspath $(lastword $(MAKEFILE_LIST))))

EXTENSION_NAME=rusty_quack

# Mark the extension as C_STRUCT_UNSTABLE: DuckDB 2.x requires the _init_c_api_v2 entrypoint.
# Binaries load only in the exact TARGET_DUCKDB_VERSION, not in newer DuckDB releases.
USE_UNSTABLE_C_API=1
CAPI_VERSION=2

# Target DuckDB version
TARGET_DUCKDB_VERSION=v2.0.1

all: configure debug

# Include makefiles from DuckDB
include extension-ci-tools/makefiles/c_api_extensions/base.Makefile
include extension-ci-tools/makefiles/c_api_extensions/rust.Makefile

# Build workspace libraries rather than the CI tools' Wasm example target.
IS_EXAMPLE=
ifneq ($(DUCKDB_WASM_PLATFORM),)
	TARGET_INFO=--target $(TARGET) --package rusty_quack_wasm
else
	TARGET_INFO+=--package rusty_quack
endif

# `make debug NO_STD=1` builds the extension without std, which needs panic = "abort".
# Pass it to the test targets too: tests of std-only functions `require-env RUSTY_QUACK_STD`.
ifneq ($(NO_STD),)
	TARGET_INFO+=--no-default-features
	export CARGO_PROFILE_DEV_PANIC=abort
	export CARGO_PROFILE_RELEASE_PANIC=abort
	export RUSTY_QUACK_NO_STD=1
else
	export RUSTY_QUACK_STD=1
endif

configure: venv platform extension_version

debug: build_extension_library_debug build_extension_with_metadata_debug
release: build_extension_library_release build_extension_with_metadata_release

test: test_debug
test_debug: test_extension_debug
test_release: test_extension_release

clean: clean_build clean_rust
clean_all: clean_configure clean
