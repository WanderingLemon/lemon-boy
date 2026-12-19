pub struct CPU {
    af: u16,
    bc: u16,
    de: u16,
    hl: u16,
    sp: u16,
    pc: u16,
}

impl CPU {
    /// Initialize the CPU to it's startup state
    pub fn init() -> Self {
        return CPU {
            af: 0,
            bc: 0,
            de: 0,
            hl: 0,
            sp: 0,
            // NOTE: This may need to be changed later if we also want to add
            // the boot ROM, as that starts at 0x0000. 0x0100 is just where the
            // game ROM gets control.
            pc: 0x100,
        };
    }

    /// General use function for loading a 8-bit value into a 8-bit register
    /// given the register number.
    pub fn ld_r8(&mut self, reg_num: u8, val: u8) {
        match reg_num {
            0 => self.bc = Self::load_upper(self.bc, val),
            1 => self.bc = Self::load_lower(self.bc, val),
            2 => self.de = Self::load_upper(self.de, val),
            3 => self.de = Self::load_lower(self.de, val),
            4 => self.hl = Self::load_upper(self.hl, val),
            5 => self.hl = Self::load_lower(self.hl, val),
            // TODO: Add this in once we start working on memory
            6 => {} // Load memory pointed to by HL with the value given
            7 => self.bc = Self::load_upper(self.af, val),

            // NOTE: This should never be triggered, as the ISA only
            // gives 3 bits for register number. If this happens,
            // something has gone very wrong
            _ => panic!("Received a register value that exceeded 7"),
        }
    }

    /// General use function for loading a 16-bit value into a 16-bit register
    /// given the register number.
    pub fn ld_r16(&mut self, reg_num: u8, val: u16) {
        match reg_num {
            0 => self.bc = val,
            1 => self.de = val,
            2 => self.hl = val,
            3 => self.sp = val,
            _ => panic!("Received a register value that exceeded 3"),
        }
    }

    /// Loads just the flag register. This will only be called internally.
    fn load_flags(&mut self, val: u8) {
        self.af = Self::load_lower(self.af, val);
    }

    /// Given a current 16-bit register value, and an 8-bit value that is to be
    /// stored, replace the upper 8 bits with the new value.
    fn load_upper(current: u16, new: u8) -> u16 {
        let mut res = current & 0x00FF; // Mask off upper byte
        res |= (new as u16) << 8; // Shift and OR in the upper byte
        return res;
    }

    /// Given a current 16-bit register value, and an 8-bit value that is to be
    /// stored, replace the lower 8 bits with the new value.
    fn load_lower(current: u16, new: u8) -> u16 {
        let mut res = current & 0xFF00; // Mask off lower byte
        res |= new as u16; // OR in the lower byte
        return res;
    }
}
