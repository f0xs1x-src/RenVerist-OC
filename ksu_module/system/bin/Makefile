CC ?= clang
CFLAGS ?= -O2 -Wall -Wextra -Wno-sign-compare -std=c11 -D_POSIX_C_SOURCE=200809L
LDFLAGS ?= -static -s

CARGO ?= cargo
CARGO_TARGET ?= aarch64-linux-android

KOPATCH_SRC := src/kopatch/main.c src/kopatch/crc_table.c src/kopatch/elf_patcher.c
KOPATCH_HDR := src/kopatch/kopatch.h
MTKVOLT_DIR := src/mtkvolt
MTKVOLT_SRC := $(MTKVOLT_DIR)/src/main.rs $(MTKVOLT_DIR)/src/parser.rs \
               $(MTKVOLT_DIR)/src/paths.rs $(MTKVOLT_DIR)/src/voltage.rs
MTKVOLT_BIN := $(MTKVOLT_DIR)/target/$(CARGO_TARGET)/release/mtkvolt

.PHONY: all kopatch mtkvolt clean

all: kopatch mtkvolt

kopatch: $(KOPATCH_SRC) $(KOPATCH_HDR)
	$(CC) $(CFLAGS) $(KOPATCH_SRC) -o $@ $(LDFLAGS)

mtkvolt: $(MTKVOLT_SRC) $(MTKVOLT_DIR)/Cargo.toml $(MTKVOLT_DIR)/Cargo.lock
	cd $(MTKVOLT_DIR) && $(CARGO) build --release --target $(CARGO_TARGET)
	cp $(MTKVOLT_BIN) $@

clean:
	rm -f kopatch mtkvolt kopatch-arm64 kopatch-arm32
	rm -rf $(MTKVOLT_DIR)/target
