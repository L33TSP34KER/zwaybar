TARGET    ?= zwaybar
SRC_DIR   := src
ENTRY     := $(SRC_DIR)/main.rs
SRCS      := $(shell find $(SRC_DIR) -type f -name '*.rs' 2>/dev/null)

RUSTC     ?= rustc
CC        ?= cc
EDITION   ?= 2024

LDFLAGS   ?=
RUSTFLAGS ?=
LINK_ARGS := $(addprefix -C link-arg=,$(LDFLAGS))
BASE_FLAGS := --edition $(EDITION) -C linker=$(CC) $(LINK_ARGS) $(RUSTFLAGS)

DEBUG_FLAGS   := -g
RELEASE_FLAGS := -C opt-level=3

.PHONY: all debug release check run clean

all: debug

debug: $(TARGET)

$(TARGET): $(ENTRY) $(SRCS)
	$(RUSTC) $(BASE_FLAGS) $(DEBUG_FLAGS) $(ENTRY) -o $@

release: $(ENTRY) $(SRCS)
	$(RUSTC) $(BASE_FLAGS) $(RELEASE_FLAGS) $(ENTRY) -o $(TARGET)

check: $(ENTRY) $(SRCS)
	$(RUSTC) $(BASE_FLAGS) --emit=metadata $(ENTRY) -o $(TARGET).rmeta
	rm -f $(TARGET).rmeta

run: $(TARGET)
	./$(TARGET)

clean:
	rm -f $(TARGET)
