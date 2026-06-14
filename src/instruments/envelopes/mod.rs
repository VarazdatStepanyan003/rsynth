pub mod linear_adr;

pub enum Envelopes {
    LinearADR(usize, usize, usize, usize),
}

pub trait Envelope {
    fn profile(&self, t: usize) -> f32;
}

impl Envelope for Envelopes {
    fn profile(&self, t: usize) -> f32 {
        match self {
            Envelopes::LinearADR(atk, dec, prs, res) => {
                linear_adr::profile(t, *atk, *dec, *prs, *res)
            }
        }
    }
}
