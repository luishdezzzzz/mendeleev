//! Analizador de fórmulas químicas y calculadoras (masa molar, moles, partículas, % composición).

use crate::elements;

/// Número de Avogadro (valor exacto SI 2019), mol⁻¹.
pub const AVOGADRO: f64 = 6.022_140_76e23;

/// Lista de (número atómico, cantidad de átomos) en orden de aparición.
pub type Composicion = Vec<(u8, u64)>;

fn sumar(destino: &mut Composicion, origen: &Composicion, factor: u64) {
    for &(z, n) in origen {
        match destino.iter_mut().find(|(zz, _)| *zz == z) {
            Some(e) => e.1 += n * factor,
            None => destino.push((z, n * factor)),
        }
    }
}

struct Analizador {
    c: Vec<char>,
    i: usize,
}

impl Analizador {
    fn numero(&mut self) -> Result<Option<u64>, String> {
        let ini = self.i;
        while self.i < self.c.len() && self.c[self.i].is_ascii_digit() {
            self.i += 1;
        }
        if ini == self.i {
            return Ok(None);
        }
        let n: u64 = self.c[ini..self.i]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| "número demasiado grande".to_string())?;
        if n == 0 {
            return Err("los subíndices y coeficientes deben ser mayores que 0".into());
        }
        Ok(Some(n))
    }

    fn grupo(&mut self, cierre: Option<char>) -> Result<Composicion, String> {
        let mut out: Composicion = Vec::new();
        while self.i < self.c.len() {
            let ch = self.c[self.i];
            if ch.is_whitespace() {
                self.i += 1;
                continue;
            }
            if Some(ch) == cierre {
                return Ok(out);
            }
            match ch {
                'A'..='Z' => {
                    let mut sim = ch.to_string();
                    self.i += 1;
                    if self.i < self.c.len() && self.c[self.i].is_ascii_lowercase() {
                        sim.push(self.c[self.i]);
                        self.i += 1;
                    }
                    let e = elements::por_simbolo(&sim)
                        .ok_or_else(|| format!("símbolo de elemento desconocido: '{sim}'"))?;
                    let k = self.numero()?.unwrap_or(1);
                    sumar(&mut out, &vec![(e.z, 1)], k);
                }
                '(' | '[' | '{' => {
                    let cl = match ch {
                        '(' => ')',
                        '[' => ']',
                        _ => '}',
                    };
                    self.i += 1;
                    let sub = self.grupo(Some(cl))?;
                    self.i += 1; // consume el cierre (garantizado por `grupo`)
                    let k = self.numero()?.unwrap_or(1);
                    sumar(&mut out, &sub, k);
                }
                ')' | ']' | '}' => return Err(format!("'{ch}' sin su paréntesis de apertura")),
                '·' | '.' | '*' | '•' => {
                    self.i += 1;
                    let k = self.numero()?.unwrap_or(1);
                    let sub = self.grupo(cierre)?;
                    sumar(&mut out, &sub, k);
                    return Ok(out);
                }
                c if c.is_ascii_digit() => {
                    return Err(format!("número '{c}' sin elemento que lo preceda"))
                }
                c => return Err(format!("carácter no válido en la fórmula: '{c}'")),
            }
        }
        match cierre {
            Some(cl) => Err(format!("falta cerrar con '{cl}'")),
            None => Ok(out),
        }
    }
}

/// Analiza una fórmula como `H2O`, `Ca(OH)2`, `Al2(SO4)3` o `CuSO4·5H2O`.
pub fn parsear(formula: &str) -> Result<Composicion, String> {
    let mut a = Analizador {
        c: formula.chars().collect(),
        i: 0,
    };
    let comp = a.grupo(None)?;
    if comp.is_empty() {
        return Err("la fórmula está vacía".into());
    }
    Ok(comp)
}

pub fn masa_molar(comp: &Composicion) -> f64 {
    comp.iter()
        .map(|&(z, n)| elements::por_z(z).masa * n as f64)
        .sum()
}

#[derive(Clone, Copy, Debug)]
pub enum Entrada {
    Gramos(f64),
    Moles(f64),
    Particulas(f64),
}

#[derive(Clone, Debug)]
pub struct Calculo {
    pub comp: Composicion,
    pub masa_molar: f64,
    pub atomos_por_unidad: u64,
    pub moles: Option<f64>,
    pub gramos: Option<f64>,
    pub particulas: Option<f64>,
    pub atomos: Option<f64>,
}

pub struct Fila {
    pub z: u8,
    pub cantidad: u64,
    pub masa: f64,
    pub porcentaje: f64,
}

pub fn calcular(formula: &str, entrada: Option<Entrada>) -> Result<Calculo, String> {
    let comp = parsear(formula)?;
    let mm = masa_molar(&comp);
    let apu: u64 = comp.iter().map(|c| c.1).sum();
    let mut r = Calculo {
        comp,
        masa_molar: mm,
        atomos_por_unidad: apu,
        moles: None,
        gramos: None,
        particulas: None,
        atomos: None,
    };
    if let Some(e) = entrada {
        let v = match e {
            Entrada::Gramos(v) | Entrada::Moles(v) | Entrada::Particulas(v) => v,
        };
        if !v.is_finite() || v < 0.0 {
            return Err("la cantidad debe ser un número no negativo".into());
        }
        let moles = match e {
            Entrada::Gramos(g) => g / mm,
            Entrada::Moles(n) => n,
            Entrada::Particulas(p) => p / AVOGADRO,
        };
        r.moles = Some(moles);
        r.gramos = Some(moles * mm);
        r.particulas = Some(moles * AVOGADRO);
        r.atomos = Some(moles * AVOGADRO * apu as f64);
    }
    Ok(r)
}

pub fn composicion(c: &Calculo) -> Vec<Fila> {
    c.comp
        .iter()
        .map(|&(z, n)| {
            let masa = elements::por_z(z).masa * n as f64;
            Fila {
                z,
                cantidad: n,
                masa,
                porcentaje: masa / c.masa_molar * 100.0,
            }
        })
        .collect()
}

/// Formato numérico legible: notación científica para magnitudes extremas.
pub fn fmt(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if x.abs() >= 1e6 || x.abs() < 1e-3 {
        return format!("{x:.4e}");
    }
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(f: &str) -> f64 {
        masa_molar(&parsear(f).unwrap())
    }

    #[test]
    fn masas_molares() {
        assert!((mm("H2O") - 18.015).abs() < 0.001);
        assert!((mm("CO2") - 44.009).abs() < 0.001);
        assert!((mm("Ca(OH)2") - 74.092).abs() < 0.01);
        assert!((mm("Al2(SO4)3") - 342.15).abs() < 0.05);
        assert!((mm("C6H12O6") - 180.156).abs() < 0.01);
    }

    #[test]
    fn hidratos_y_anidados() {
        assert!((mm("CuSO4·5H2O") - 249.68).abs() < 0.05);
        assert!((mm("CuSO4.5H2O") - mm("CuSO4·5H2O")).abs() < 1e-9);
        assert!((mm("K4[Fe(CN)6]") - 368.35).abs() < 0.05);
        assert_eq!(
            parsear("Fe2(SO4)3").unwrap(),
            vec![(26, 2), (16, 3), (8, 12)]
        );
    }

    #[test]
    fn errores() {
        assert!(parsear("").is_err());
        assert!(parsear("Xx2").is_err());
        assert!(parsear("Ca(OH2").is_err());
        assert!(parsear("H2O)").is_err());
        assert!(parsear("2H").is_err());
        assert!(parsear("H0").is_err());
    }

    #[test]
    fn conversiones() {
        let c = calcular("H2O", Some(Entrada::Gramos(18.015))).unwrap();
        assert!((c.moles.unwrap() - 1.0).abs() < 1e-9);
        assert!((c.particulas.unwrap() / AVOGADRO - 1.0).abs() < 1e-9);
        assert!((c.atomos.unwrap() / AVOGADRO - 3.0).abs() < 1e-9);
        assert!(calcular("H2O", Some(Entrada::Moles(-1.0))).is_err());
    }

    #[test]
    fn porcentajes_suman_100() {
        let c = calcular("C6H12O6", None).unwrap();
        let t: f64 = composicion(&c).iter().map(|f| f.porcentaje).sum();
        assert!((t - 100.0).abs() < 1e-9);
    }
}
