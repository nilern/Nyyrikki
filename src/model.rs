#[derive(Debug, Clone, Copy)]
pub struct PitchClass(u8);

impl PitchClass {
    const MAX: u8 = 11u8;
}

impl TryFrom<u8> for PitchClass {
    type Error = ();

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        if n <= Self::MAX { Ok(Self(n)) } else { Err(()) }
    }
}

#[derive(Debug)]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    pub fn new() -> Self { PitchClassSet(0) }

    pub fn contains(&self, pc: PitchClass) -> bool { (self.0 & (1 << pc.0)) != 0 }
}
