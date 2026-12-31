CC ?= clang
CFLAGS = -O2 -Wall -Wextra -std=c11 -D_POSIX_C_SOURCE=200809L
LDFLAGS = -static -s

SRC_DIR = src
SRCS = $(SRC_DIR)/main.c $(SRC_DIR)/crc_table.c $(SRC_DIR)/elf_patcher.c
HDR = $(SRC_DIR)/kopatch.h
TARGET = kopatch

all: $(TARGET)

$(TARGET): $(SRCS) $(HDR)
	$(CC) $(CFLAGS) $(SRCS) -o $(TARGET) $(LDFLAGS)

ndk-arm64:
	aarch64-linux-android29-clang $(CFLAGS) $(SRCS) -o kopatch-arm64 $(LDFLAGS)

ndk-arm32:
	armv7a-linux-androideabi29-clang $(CFLAGS) $(SRCS) -o kopatch-arm32 $(LDFLAGS)

clean:
	rm -f $(TARGET) kopatch-arm64 kopatch-arm32
