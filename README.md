# rhip8

A CHIP-8 emulator written in Rust, using SDL3 for video and input.

![screenshot](docs/ibm_logo.png)

## Features
- Full CHIP-8 instruction set
- 64x32 display

## Build & Run

Requirements: Rust (stable), SDL3 installed on your system.

```
cargo run --release -- roms/6-keypad.ch8
```

## Controls

CHIP-8's hex keypad is mapped to the left side of a QWERTY keyboard:

| CHIP-8 | | | |      | Keyboard | | | |
|--------|---|---|---|--|----------|---|---|---|
| 1 | 2 | 3 | C |  | 1 | 2 | 3 | 4 |
| 4 | 5 | 6 | D |  | Q | W | E | R |
| 7 | 8 | 9 | E |  | A | S | D | F |
| A | 0 | B | F |  | Z | X | C | V |

`Esc` quits.

## Testing
Passes these test ROMs:
- [x] IBM logo
- [x] corax+ opcode test
- [x] flags test
- [x] keypad test (6-keypad)
- [x] beep test

## Project Layout
- `src/cpu.rs`: fetch/decode/execute, memory, registers
- `src/main.rs`: SDL3 window, input, and main loop

## Known Issues / TODO
- No sound output yet
- Quirk toggles (shift, load/store, jump) not configurable

## Resources
- Timendus's CHIP-8 test suite
- Cowgod's CHIP-8 technical reference
