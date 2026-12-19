#!/usr/bin/env python3
"""Convert an RP2040 32-bit little-endian ELF binary to a UF2 image."""

import struct
import sys
from pathlib import Path

UF2_MAGIC_START0 = 0x0A324655
UF2_MAGIC_START1 = 0x9E5D5157
UF2_MAGIC_END = 0x0AB16F30
UF2_FLAG_FAMILY_ID_PRESENT = 0x00002000
RP2040_FAMILY_ID = 0xE48BFF56

FLASH_START = 0x10000000
FLASH_END = 0x11000000
PAGE_SIZE = 256


def elf_to_uf2(elf_path: Path, uf2_path: Path) -> tuple[int, int]:
    data = elf_path.read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 1 or data[5] != 1:
        raise ValueError("Not a 32-bit little-endian ELF file")

    e_phoff, = struct.unpack_from("<I", data, 28)
    e_phentsize, e_phnum = struct.unpack_from("<HH", data, 42)

    pages: dict[int, bytearray] = {}
    for i in range(e_phnum):
        off = e_phoff + i * e_phentsize
        p_type, p_offset, _p_vaddr, p_paddr, p_filesz, _p_memsz, _p_flags, _p_align = (
            struct.unpack_from("<IIIIIIII", data, off)
        )
        if p_type != 1 or p_filesz == 0:
            continue
        if not (FLASH_START <= p_paddr < FLASH_END):
            continue

        seg = data[p_offset : p_offset + p_filesz]
        addr = p_paddr
        pos = 0
        while pos < len(seg):
            page_addr = addr & ~(PAGE_SIZE - 1)
            page_off = addr - page_addr
            chunk = min(PAGE_SIZE - page_off, len(seg) - pos)
            buf = pages.setdefault(page_addr, bytearray(PAGE_SIZE))
            buf[page_off : page_off + chunk] = seg[pos : pos + chunk]
            addr += chunk
            pos += chunk

    sorted_addrs = sorted(pages.keys())
    if not sorted_addrs:
        raise ValueError("No flash PT_LOAD segments found in ELF")

    num_blocks = len(sorted_addrs)
    out = bytearray()
    for block_no, page_addr in enumerate(sorted_addrs):
        payload = bytes(pages[page_addr])
        header = struct.pack(
            "<IIIIIIII",
            UF2_MAGIC_START0,
            UF2_MAGIC_START1,
            UF2_FLAG_FAMILY_ID_PRESENT,
            page_addr,
            PAGE_SIZE,
            block_no,
            num_blocks,
            RP2040_FAMILY_ID,
        )
        padding = b"\x00" * (476 - PAGE_SIZE)
        footer = struct.pack("<I", UF2_MAGIC_END)
        out.extend(header)
        out.extend(payload)
        out.extend(padding)
        out.extend(footer)

    uf2_path.write_bytes(out)
    return num_blocks, sorted_addrs[0]


def main() -> None:
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <input.elf> <output.uf2>", file=sys.stderr)
        sys.exit(1)
    elf_path = Path(sys.argv[1])
    uf2_path = Path(sys.argv[2])
    num_blocks, first_addr = elf_to_uf2(elf_path, uf2_path)
    print(
        f"Wrote {uf2_path} ({num_blocks} blocks, {num_blocks * PAGE_SIZE} bytes flash, "
        f"start=0x{first_addr:08X})"
    )


if __name__ == "__main__":
    main()
