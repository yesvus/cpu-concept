// ─── Opcode Encoding ────────────────────────────────────────────────────────
// Each instruction is encoded as a sequence of raw bytes in program memory:
//
//   LoadConst(reg, val)  → [ 0x01, reg, val ]
//   Add(dst, src)        → [ 0x02, dst, src ]
//   Store(reg, addr)     → [ 0x03, reg, addr ]
//   Print(reg)           → [ 0x04, reg ]
//   Halt                 → [ 0xFF ]
// ─────────────────────────────────────────────────────────────────────────────

/// Decoded instruction variants.
#[derive(Debug)]
enum Opcode {
    /// Load an immediate constant into a register: R[reg] = val
    LoadConst(u8, u8),
    /// Add source register into destination register: R[dst] += R[src]
    Add(u8, u8),
    /// Store a register's value to a memory address: RAM[addr] = R[reg]
    Store(u8, u8),
    /// Print the decimal value of a register to stdout.
    Print(u8),
    /// Halt execution.
    Halt,
}

/// General-purpose registers (R0–R3) and a 16-bit Program Counter.
#[derive(Debug, Default)]
struct Registers {
    r: [u8; 4],
    pc: u16,
}

impl Registers {
    /// Read a register, returning 0 for out-of-range indices.
    #[inline(always)]
    fn read(&self, idx: u8) -> u8 {
        self.r.get(idx as usize).copied().unwrap_or(0)
    }

    /// Write a register; silently ignores out-of-range indices.
    #[inline(always)]
    fn write(&mut self, idx: u8, val: u8) {
        if let Some(slot) = self.r.get_mut(idx as usize) {
            *slot = val;
        }
    }
}

/// The Virtual CPU state.
struct Cpu {
    ram: [u8; 256],
    reg: Registers,
    halted: bool,
}

impl Cpu {
    /// Initialise a new CPU with zeroed RAM/registers, then copy the program in.
    fn new(program: &[u8]) -> Self {
        let mut ram = [0u8; 256];
        let len = program.len().min(256);
        ram[..len].copy_from_slice(&program[..len]);
        Cpu {
            ram,
            reg: Registers::default(),
            halted: false,
        }
    }

    /// Fetch one byte from RAM at the current PC, advancing PC by 1.
    /// Returns `None` if PC is out of bounds.
    #[inline(always)]
    fn fetch(&mut self) -> Option<u8> {
        let byte = self.ram.get(self.reg.pc as usize).copied()?;
        self.reg.pc = self.reg.pc.wrapping_add(1);
        Some(byte)
    }

    /// Decode the next instruction from the byte stream.
    fn decode(&mut self) -> Option<Opcode> {
        let op = self.fetch()?;
        match op {
            0x01 => {
                let reg = self.fetch()?;
                let val = self.fetch()?;
                Some(Opcode::LoadConst(reg, val))
            }
            0x02 => {
                let dst = self.fetch()?;
                let src = self.fetch()?;
                Some(Opcode::Add(dst, src))
            }
            0x03 => {
                let reg  = self.fetch()?;
                let addr = self.fetch()?;
                Some(Opcode::Store(reg, addr))
            }
            0x04 => {
                let reg = self.fetch()?;
                Some(Opcode::Print(reg))
            }
            0xFF => Some(Opcode::Halt),
            unknown => {
                eprintln!("[CPU] Unknown opcode 0x{unknown:02X} at PC={}", self.reg.pc - 1);
                None
            }
        }
    }

    /// Execute one instruction cycle: fetch → decode → execute.
    /// Returns `true` while the CPU is still running.
    fn step(&mut self) -> bool {
        if self.halted {
            return false;
        }

        match self.decode() {
            Some(Opcode::LoadConst(reg, val)) => {
                self.reg.write(reg, val);
            }
            Some(Opcode::Add(dst, src)) => {
                let result = self.reg.read(dst).wrapping_add(self.reg.read(src));
                self.reg.write(dst, result);
            }
            Some(Opcode::Store(reg, addr)) => {
                self.ram[addr as usize] = self.reg.read(reg);
            }
            Some(Opcode::Print(reg)) => {
                println!("R{reg} = {}", self.reg.read(reg));
            }
            Some(Opcode::Halt) | None => {
                self.halted = true;
                return false;
            }
        }

        true
    }

    /// Run the CPU until it halts.
    fn run(&mut self) {
        while self.step() {}
    }
}

fn main() {
    // Program: load 10 → R0, load 20 → R1, R0 += R1, print R0, halt.
    #[rustfmt::skip]
    let program: Vec<u8> = vec![
        0x01, 0, 10,   // LoadConst R0, 10
        0x01, 1, 20,   // LoadConst R1, 20
        0x02, 0, 1,    // Add       R0, R1   (R0 = 10 + 20 = 30)
        0x04, 0,       // Print     R0
        0xFF,          // Halt
    ];

    let mut cpu = Cpu::new(&program);
    cpu.run();
}
