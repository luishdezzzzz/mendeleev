//! Configuraciones electrónicas: regla de Madelung + excepciones experimentales conocidas.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subcapa {
    pub n: u8,
    pub l: u8,
    pub e: u8,
}

impl Subcapa {
    pub fn texto(&self) -> String {
        format!(
            "{}{}{}",
            self.n,
            ['s', 'p', 'd', 'f'][self.l as usize],
            sup(self.e)
        )
    }
}

fn sup(n: u8) -> String {
    const S: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string()
        .chars()
        .map(|c| S[c.to_digit(10).unwrap() as usize])
        .collect()
}

/// (Z, subcapa origen, subcapa destino, electrones movidos) respecto al llenado de Madelung.
type Excepcion = (u8, (u8, u8), (u8, u8), u8);

const EXCEPCIONES: &[Excepcion] = &[
    (24, (4, 0), (3, 2), 1),
    (29, (4, 0), (3, 2), 1),
    (41, (5, 0), (4, 2), 1),
    (42, (5, 0), (4, 2), 1),
    (44, (5, 0), (4, 2), 1),
    (45, (5, 0), (4, 2), 1),
    (46, (5, 0), (4, 2), 2),
    (47, (5, 0), (4, 2), 1),
    (57, (4, 3), (5, 2), 1),
    (58, (4, 3), (5, 2), 1),
    (64, (4, 3), (5, 2), 1),
    (78, (6, 0), (5, 2), 1),
    (79, (6, 0), (5, 2), 1),
    (89, (5, 3), (6, 2), 1),
    (90, (5, 3), (6, 2), 2),
    (91, (5, 3), (6, 2), 1),
    (92, (5, 3), (6, 2), 1),
    (93, (5, 3), (6, 2), 1),
    (96, (5, 3), (6, 2), 1),
    (103, (6, 2), (7, 1), 1),
];

const GASES_NOBLES: [(u8, &str); 6] = [
    (2, "He"),
    (10, "Ne"),
    (18, "Ar"),
    (36, "Kr"),
    (54, "Xe"),
    (86, "Rn"),
];

pub fn es_excepcion(z: u8) -> bool {
    EXCEPCIONES.iter().any(|x| x.0 == z)
}

fn orden_madelung() -> Vec<(u8, u8)> {
    let mut v = Vec::new();
    for n in 1..=7u8 {
        for l in 0..=3u8 {
            if l < n {
                v.push((n, l));
            }
        }
    }
    v.sort_by_key(|&(n, l)| (n + l, n));
    v
}

fn llenar(z: u8) -> Vec<Subcapa> {
    let mut restante = z;
    let mut v: Vec<Subcapa> = orden_madelung()
        .into_iter()
        .map(|(n, l)| {
            let cap = 2 * (2 * l + 1);
            let e = restante.min(cap);
            restante -= e;
            Subcapa { n, l, e }
        })
        .collect();
    for &(_, (n0, l0), (n1, l1), k) in EXCEPCIONES.iter().filter(|x| x.0 == z) {
        v.iter_mut().find(|s| s.n == n0 && s.l == l0).unwrap().e -= k;
        v.iter_mut().find(|s| s.n == n1 && s.l == l1).unwrap().e += k;
    }
    v.retain(|s| s.e > 0);
    v.sort_by_key(|s| (s.n, s.l));
    v
}

#[derive(Clone, Debug)]
pub struct Configuracion {
    pub z: u8,
    pub subcapas: Vec<Subcapa>,
}

impl Configuracion {
    pub fn de(z: u8) -> Self {
        Configuracion {
            z,
            subcapas: llenar(z),
        }
    }

    pub fn completa(&self) -> String {
        self.subcapas
            .iter()
            .map(Subcapa::texto)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Notación abreviada con el gas noble anterior, p. ej. `[Ar] 3d⁶ 4s²`.
    pub fn abreviada(&self) -> String {
        let Some(&(zn, simbolo)) = GASES_NOBLES.iter().rev().find(|(zn, _)| *zn < self.z) else {
            return self.completa();
        };
        let nucleo = llenar(zn);
        let resto: Vec<String> = self
            .subcapas
            .iter()
            .filter_map(|s| {
                let en_nucleo = nucleo
                    .iter()
                    .find(|c| c.n == s.n && c.l == s.l)
                    .map_or(0, |c| c.e);
                (s.e > en_nucleo).then(|| {
                    Subcapa {
                        e: s.e - en_nucleo,
                        ..*s
                    }
                    .texto()
                })
            })
            .collect();
        format!("[{}] {}", simbolo, resto.join(" "))
    }

    /// Electrones por capa principal (K, L, M, ...).
    pub fn capas(&self) -> Vec<u32> {
        let max = self.subcapas.iter().map(|s| s.n).max().unwrap_or(0);
        (1..=max)
            .map(|n| {
                self.subcapas
                    .iter()
                    .filter(|s| s.n == n)
                    .map(|s| s.e as u32)
                    .sum()
            })
            .collect()
    }

    /// Electrones de valencia (capa más externa; en bloque d/f se suman d y f incompletas).
    pub fn valencia(&self) -> u32 {
        let nmax = self.subcapas.iter().map(|s| s.n).max().unwrap_or(0);
        let mut v: u32 = self
            .subcapas
            .iter()
            .filter(|s| s.n == nmax)
            .map(|s| s.e as u32)
            .sum();
        for s in &self.subcapas {
            let cap = 2 * (2 * s.l as u32 + 1);
            if s.l >= 2 && s.n < nmax && (s.e as u32) < cap {
                v += s.e as u32;
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abrev(z: u8) -> String {
        Configuracion::de(z).abreviada()
    }

    #[test]
    fn casos_regulares() {
        assert_eq!(Configuracion::de(1).completa(), "1s¹");
        assert_eq!(Configuracion::de(8).completa(), "1s² 2s² 2p⁴");
        assert_eq!(abrev(26), "[Ar] 3d⁶ 4s²");
        assert_eq!(abrev(35), "[Ar] 3d¹⁰ 4s² 4p⁵");
        assert_eq!(abrev(92), "[Rn] 5f³ 6d¹ 7s²");
    }

    #[test]
    fn excepciones() {
        assert_eq!(abrev(24), "[Ar] 3d⁵ 4s¹");
        assert_eq!(abrev(29), "[Ar] 3d¹⁰ 4s¹");
        assert_eq!(abrev(46), "[Kr] 4d¹⁰");
        assert_eq!(abrev(79), "[Xe] 4f¹⁴ 5d¹⁰ 6s¹");
        assert_eq!(abrev(103), "[Rn] 5f¹⁴ 7s² 7p¹");
    }

    #[test]
    fn total_de_electrones_correcto() {
        for z in 1..=118u8 {
            let total: u32 = Configuracion::de(z).capas().iter().sum();
            assert_eq!(total, z as u32, "Z={z}");
        }
    }

    #[test]
    fn valencia() {
        assert_eq!(Configuracion::de(17).valencia(), 7);
        assert_eq!(Configuracion::de(11).valencia(), 1);
        assert_eq!(Configuracion::de(26).valencia(), 8);
    }
}
