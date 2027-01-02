CC ?= clang
CFLAGS ?= -O2 -Wall -Wextra -Wno-sign-compare -std=c11 -D_POSIX_C_SOURCE=200809L
LDFLAGS ?= -static -s

CARGO ?= cargo
CARGO_TARGET ?= aarch64-linux-android

# Binaries are written to system/bin, one level up.
OUT := ..

KOPATCH_SRC := kopatch/main.c kopatch/crc_table.c kopatch/elf_patcher.c
KOPATCH_HDR := kopatch/kopatch.h
GPUVOLT_SRC := $(wildcard gpuvolt/src/*.rs) gpuvolt/Cargo.toml gpuvolt/Cargo.lock
GPUVOLT_BIN := gpuvolt/target/$(CARGO_TARGET)/release/gpuvolt

.PHONY: all kopatch gpuvolt clean

all: kopatch gpuvolt

kopatch: $(OUT)/kopatch
gpuvolt: $(OUT)/gpuvolt

$(OUT)/kopatch: $(KOPATCH_SRC) $(KOPATCH_HDR)
	$(CC) $(CFLAGS) $(KOPATCH_SRC) -o $@ $(LDFLAGS)

$(OUT)/gpuvolt: $(GPUVOLT_SRC)
	cd gpuvolt && $(CARGO) build --release --target $(CARGO_TARGET)
	cp $(GPUVOLT_BIN) $@

clean:
	rm -f $(OUT)/kopatch $(OUT)/gpuvolt $(OUT)/kopatch-arm64 $(OUT)/kopatch-arm32
	rm -rf gpuvolt/target
