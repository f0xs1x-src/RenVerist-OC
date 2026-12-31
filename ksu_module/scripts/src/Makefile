# Build the GPU auto-voltage helper.
# Cross builds (CI): make RUSTC=rustc RUSTFLAGS="--target aarch64-linux-android -C linker=..."
# The compiled binary is placed in the parent scripts/ directory.
RUSTC ?= rustc
RUSTFLAGS ?=
OUT ?= ../gpu_auto_volt
SRCS = main.rs paths.rs parser.rs voltage.rs

.PHONY: all clean

all: $(OUT)

$(OUT): $(SRCS)
	$(RUSTC) --edition 2021 -O $(RUSTFLAGS) main.rs -o $@

clean:
	rm -f $(OUT)
