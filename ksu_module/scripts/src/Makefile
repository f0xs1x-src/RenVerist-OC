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
