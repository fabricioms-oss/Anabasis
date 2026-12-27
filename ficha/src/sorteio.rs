//! Sorteio determinístico. Só soma e multiplicação: nada de ln, sin ou exp da biblioteca do sistema,
//! que podem diferir entre Windows e Linux no último bit e mudar a batalha.

pub struct Sorteio(u64);

impl Sorteio {
    pub fn novo(semente: u64) -> Self {
        Sorteio(semente)
    }

    /// splitmix64.
    pub fn u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniforme em [0, 1).
    pub fn unif(&mut self) -> f32 {
        (self.u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Aproximadamente normal (média 0, desvio 1): soma de 12 uniformes menos 6.
    pub fn normal(&mut self) -> f32 {
        let mut t = 0.0;
        for _ in 0..12 {
            t += self.unif();
        }
        t - 6.0
    }
}
