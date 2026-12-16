//! Base de datos de los 118 elementos (incrustada en el binario, funciona sin conexión).

use std::sync::OnceLock;

const CSV: &str = include_str!("../data/elementos.csv");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Categoria {
    MetalAlcalino,
    Alcalinoterreo,
    Lantanido,
    Actinido,
    Transicion,
    Postransicional,
    Metaloide,
    NoMetal,
    Halogeno,
    GasNoble,
}

impl Categoria {
    pub const TODAS: [Categoria; 10] = [
        Categoria::MetalAlcalino,
        Categoria::Alcalinoterreo,
        Categoria::Lantanido,
        Categoria::Actinido,
        Categoria::Transicion,
        Categoria::Postransicional,
        Categoria::Metaloide,
        Categoria::NoMetal,
        Categoria::Halogeno,
        Categoria::GasNoble,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Categoria::MetalAlcalino => "Metal alcalino",
            Categoria::Alcalinoterreo => "Alcalinotérreo",
            Categoria::Lantanido => "Lantánido",
            Categoria::Actinido => "Actínido",
            Categoria::Transicion => "Metal de transición",
            Categoria::Postransicional => "Metal postransicional",
            Categoria::Metaloide => "Metaloide",
            Categoria::NoMetal => "No metal",
            Categoria::Halogeno => "Halógeno",
            Categoria::GasNoble => "Gas noble",
        }
    }

    /// Color ANSI de 256 colores usado en CLI y TUI.
    pub fn color(self) -> u8 {
        match self {
            Categoria::MetalAlcalino => 203,
            Categoria::Alcalinoterreo => 215,
            Categoria::Lantanido => 177,
            Categoria::Actinido => 141,
            Categoria::Transicion => 111,
            Categoria::Postransicional => 115,
            Categoria::Metaloide => 186,
            Categoria::NoMetal => 114,
            Categoria::Halogeno => 80,
            Categoria::GasNoble => 219,
        }
    }

    fn desde_codigo(c: &str) -> Categoria {
        match c {
            "ai" => Categoria::MetalAlcalino,
            "ae" => Categoria::Alcalinoterreo,
            "la" => Categoria::Lantanido,
            "ac" => Categoria::Actinido,
            "tm" => Categoria::Transicion,
            "pt" => Categoria::Postransicional,
            "md" => Categoria::Metaloide,
            "nm" => Categoria::NoMetal,
            "ha" => Categoria::Halogeno,
            "ng" => Categoria::GasNoble,
            otro => panic!("categoría desconocida en el CSV: {otro}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estado {
    Solido,
    Liquido,
    Gaseoso,
    Desconocido,
}

impl Estado {
    pub fn nombre(self) -> &'static str {
        match self {
            Estado::Solido => "Sólido",
            Estado::Liquido => "Líquido",
            Estado::Gaseoso => "Gaseoso",
            Estado::Desconocido => "Desconocido",
        }
    }

    pub fn desde_texto(s: &str) -> Option<Estado> {
        match norm(s).as_str() {
            "solido" => Some(Estado::Solido),
            "liquido" => Some(Estado::Liquido),
            "gaseoso" | "gas" => Some(Estado::Gaseoso),
            "desconocido" => Some(Estado::Desconocido),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Elemento {
    pub z: u8,
    pub simbolo: String,
    pub nombre: String,
    pub masa: f64,
    pub cat: Categoria,
    pub electronegatividad: Option<f64>,
    pub densidad: Option<f64>,
    pub fusion_k: Option<f64>,
    pub ebullicion_k: Option<f64>,
}

impl Elemento {
    pub fn periodo(&self) -> u8 {
        match self.z {
            1..=2 => 1,
            3..=10 => 2,
            11..=18 => 3,
            19..=36 => 4,
            37..=54 => 5,
            55..=86 => 6,
            _ => 7,
        }
    }

    /// Grupo IUPAC (1-18). `None` para lantánidos y actínidos (bloque f).
    pub fn grupo(&self) -> Option<u8> {
        let z = self.z;
        match z {
            1 => Some(1),
            2 => Some(18),
            3..=4 => Some(z - 2),
            5..=10 => Some(z + 8),
            11..=18 => Some(z - if z <= 12 { 10 } else { 0 }),
            19..=36 => Some(z - 18),
            37..=54 => Some(z - 36),
            55..=56 => Some(z - 54),
            57..=71 => None,
            72..=86 => Some(z - 68),
            87..=88 => Some(z - 86),
            89..=103 => None,
            _ => Some(z - 100),
        }
    }

    pub fn bloque(&self) -> char {
        match self.grupo() {
            None => 'f',
            Some(1) | Some(2) => 's',
            Some(18) if self.z == 2 => 's',
            Some(3..=12) => 'd',
            _ => 'p',
        }
    }

    /// Estado de agregación a 25 °C (298,15 K) y 1 atm.
    pub fn estado(&self) -> Estado {
        match (self.fusion_k, self.ebullicion_k) {
            (_, Some(b)) if b < 298.15 => Estado::Gaseoso,
            (Some(f), _) if f > 298.15 => Estado::Solido,
            (Some(_), Some(_)) => Estado::Liquido,
            _ => Estado::Desconocido,
        }
    }

    /// Sin isótopos estables (la masa mostrada es el número másico del isótopo más estable).
    pub fn radiactivo(&self) -> bool {
        matches!(self.z, 43 | 61 | 84..=89 | 93..=118) || matches!(self.z, 90..=92)
    }

    /// La masa es el número másico del isótopo más estable (no un peso atómico estándar).
    pub fn masa_es_isotopo(&self) -> bool {
        self.radiactivo() && !matches!(self.z, 90..=92)
    }

    /// Posición (fila, columna) en la rejilla de 10 filas x 18 columnas de la tabla.
    pub fn posicion(&self) -> (usize, usize) {
        match self.z {
            57..=71 => (8, (self.z - 57) as usize + 2),
            89..=103 => (9, (self.z - 89) as usize + 2),
            _ => (
                self.periodo() as usize - 1,
                self.grupo().unwrap() as usize - 1,
            ),
        }
    }
}

pub fn todos() -> &'static [Elemento] {
    static DATOS: OnceLock<Vec<Elemento>> = OnceLock::new();
    DATOS.get_or_init(|| {
        let num = |s: &str| s.trim().parse::<f64>().ok();
        CSV.lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let c: Vec<&str> = l.split(',').collect();
                Elemento {
                    z: c[0].parse().expect("número atómico"),
                    simbolo: c[1].to_string(),
                    nombre: c[2].to_string(),
                    masa: c[3].parse().expect("masa"),
                    cat: Categoria::desde_codigo(c[4]),
                    electronegatividad: num(c[5]),
                    densidad: num(c[6]),
                    fusion_k: num(c[7]),
                    ebullicion_k: num(c[8]),
                }
            })
            .collect()
    })
}

pub fn por_z(z: u8) -> &'static Elemento {
    &todos()[z as usize - 1]
}

/// Búsqueda exacta (sensible a mayúsculas) por símbolo; usada por el analizador de fórmulas.
pub fn por_simbolo(s: &str) -> Option<&'static Elemento> {
    todos().iter().find(|e| e.simbolo == s)
}

/// Minúsculas y sin acentos, para comparar texto de forma tolerante.
pub fn norm(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Busca un elemento por número atómico, símbolo o nombre (ignora acentos y mayúsculas;
/// acepta prefijos de nombre como "hidro").
pub fn buscar_uno(q: &str) -> Option<&'static Elemento> {
    let q = norm(q);
    if q.is_empty() {
        return None;
    }
    if let Ok(z) = q.parse::<u8>() {
        return (1..=118).contains(&z).then(|| por_z(z));
    }
    todos()
        .iter()
        .find(|e| norm(&e.simbolo) == q || norm(&e.nombre) == q)
        .or_else(|| {
            todos()
                .iter()
                .find(|e| q.len() >= 3 && norm(&e.nombre).starts_with(&q))
        })
}

fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let coste = usize::from(ca != *cb);
            cur.push((prev[j] + coste).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Nombres parecidos al texto dado (para sugerir ante errores tipográficos).
pub fn sugerencias(q: &str) -> Vec<&'static Elemento> {
    let q = norm(q);
    let mut v: Vec<(usize, &Elemento)> = todos()
        .iter()
        .map(|e| (levenshtein(&q, &norm(&e.nombre)), e))
        .filter(|(d, _)| *d <= 2)
        .collect();
    v.sort_by_key(|(d, _)| *d);
    v.into_iter().take(3).map(|(_, e)| e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hay_118_elementos_consecutivos() {
        assert_eq!(todos().len(), 118);
        for (i, e) in todos().iter().enumerate() {
            assert_eq!(e.z as usize, i + 1);
        }
    }

    #[test]
    fn grupos_y_periodos() {
        assert_eq!(buscar_uno("Fe").unwrap().grupo(), Some(8));
        assert_eq!(buscar_uno("Al").unwrap().grupo(), Some(13));
        assert_eq!(buscar_uno("Ne").unwrap().grupo(), Some(18));
        assert_eq!(buscar_uno("Og").unwrap().grupo(), Some(18));
        assert_eq!(buscar_uno("Hf").unwrap().grupo(), Some(4));
        assert_eq!(buscar_uno("Ce").unwrap().grupo(), None);
        assert_eq!(buscar_uno("Cs").unwrap().periodo(), 6);
    }

    #[test]
    fn posiciones_unicas() {
        let mut vistos = std::collections::HashSet::new();
        for e in todos() {
            assert!(
                vistos.insert(e.posicion()),
                "posición repetida: {}",
                e.simbolo
            );
        }
    }

    #[test]
    fn busqueda_tolerante() {
        assert_eq!(buscar_uno("hidrogeno").unwrap().z, 1);
        assert_eq!(buscar_uno("OXÍGENO").unwrap().simbolo, "O");
        assert_eq!(buscar_uno("79").unwrap().simbolo, "Au");
        assert_eq!(buscar_uno("hidro").unwrap().z, 1);
    }

    #[test]
    fn estados() {
        assert_eq!(buscar_uno("Hg").unwrap().estado(), Estado::Liquido);
        assert_eq!(buscar_uno("Br").unwrap().estado(), Estado::Liquido);
        assert_eq!(buscar_uno("O").unwrap().estado(), Estado::Gaseoso);
        assert_eq!(buscar_uno("Fe").unwrap().estado(), Estado::Solido);
    }
}
