# Build the GPU auto-voltage helper.
# Cross builds (CI): make RUSTC=rustc RUSTFLAGS="--target aarch64-linux-android -C linker=..."
# The compiled binary is placed in the parent scripts/ directory.
RUSTC ?= rustc
RUSTFLAGS ?=
OUT ?= ../gpu_auto_volt

.PHONY: all clean

all: $(OUT)

$(OUT): gpu_auto_volt.rs
	$(RUSTC) --edition 2021 -O $(RUSTFLAGS) $< -o $@

clean:
	rm -f $(OUT)
