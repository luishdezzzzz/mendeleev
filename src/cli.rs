//! Presentación en terminal (modo comandos) y utilidades compartidas con la TUI.

use crate::calc::{self, Calculo};
use crate::config::{self, Configuracion};
use crate::elements::{self, Categoria, Elemento, Estado};
use std::io::IsTerminal;
use std::sync::OnceLock;

fn color_activo() -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    *C.get_or_init(|| std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal())
}

fn pintar(codigo: &str, s: &str) -> String {
    if color_activo() {
        format!("\x1b[{codigo}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

fn negrita(s: &str) -> String {
    pintar("1", s)
}
fn tenue(s: &str) -> String {
    pintar("2", s)
}
fn color_cat(cat: Categoria, s: &str) -> String {
    pintar(&format!("1;38;5;{}", cat.color()), s)
}

fn opt(v: Option<f64>, unidad: &str) -> String {
    match v {
        Some(x) => format!("{} {}", calc::fmt(x), unidad)
            .trim_end()
            .to_string(),
        None => "—".into(),
    }
}

fn temperatura(k: Option<f64>) -> String {
    match k {
        Some(k) => format!("{} K ({} °C)", calc::fmt(k), calc::fmt(k - 273.15)),
        None => "—".into(),
    }
}

/// Todas las propiedades de un elemento como pares (etiqueta, valor). Las usan `info`,
/// `comparar` y el panel de detalle de la TUI.
pub fn propiedades(e: &Elemento) -> Vec<(&'static str, String)> {
    let cfg = Configuracion::de(e.z);
    let masa = if e.masa_es_isotopo() {
        format!("[{}] u (isótopo más estable)", calc::fmt(e.masa))
    } else {
        format!("{} u", calc::fmt(e.masa))
    };
    let densidad = match (e.densidad, e.estado()) {
        (Some(d), Estado::Gaseoso) => format!("{} g/L (0 °C, 1 atm)", calc::fmt(d * 1000.0)),
        (Some(d), _) => format!("{} g/cm³", calc::fmt(d)),
        (None, _) => "—".into(),
    };
    vec![
        ("Número atómico", e.z.to_string()),
        ("Símbolo", e.simbolo.clone()),
        ("Nombre", e.nombre.clone()),
        ("Masa atómica", masa),
        ("Categoría", e.cat.nombre().to_string()),
        (
            "Grupo",
            e.grupo()
                .map_or("— (bloque f)".to_string(), |g| g.to_string()),
        ),
        ("Periodo", e.periodo().to_string()),
        ("Bloque", e.bloque().to_string()),
        ("Estado (25 °C)", e.estado().nombre().to_string()),
        ("Electronegatividad", opt(e.electronegatividad, "(Pauling)")),
        ("Densidad", densidad),
        ("Punto de fusión", temperatura(e.fusion_k)),
        ("Punto de ebullición", temperatura(e.ebullicion_k)),
        ("Config. electrónica", cfg.abreviada()),
        (
            "Capas (K, L, M…)",
            cfg.capas()
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        ),
        ("e⁻ de valencia", cfg.valencia().to_string()),
        (
            "Radiactivo",
            if e.radiactivo() { "Sí" } else { "No" }.to_string(),
        ),
    ]
}

pub fn info(e: &Elemento) {
    println!();
    println!(
        "  {}  {}  {}",
        negrita(&format!("{:>3}", e.z)),
        color_cat(e.cat, &format!("{:<2}", e.simbolo)),
        negrita(&e.nombre)
    );
    println!("  {}", tenue(&"─".repeat(46)));
    for (k, v) in propiedades(e).into_iter().skip(3) {
        println!("  {:<22}{}", tenue(&format!("{k:<20}")), v);
    }
    println!();
}

pub fn configuracion(e: &Elemento, solo_abreviada: bool) {
    let cfg = Configuracion::de(e.z);
    println!();
    println!("  {} ({})", negrita(&e.nombre), e.simbolo);
    println!("  {:<20}{}", "Abreviada", cfg.abreviada());
    if !solo_abreviada {
        println!("  {:<20}{}", "Completa", cfg.completa());
        println!(
            "  {:<20}{}",
            "Capas (K, L, M…)",
            cfg.capas()
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!("  {:<20}{}", "e⁻ de valencia", cfg.valencia());
    }
    if config::es_excepcion(e.z) {
        println!(
            "\n  {}",
            tenue(
                "* Excepción a la regla de Madelung (configuración determinada experimentalmente)."
            )
        );
    }
    println!();
}

pub fn buscar(lista: &[&Elemento]) {
    if lista.is_empty() {
        println!("Sin resultados.");
        return;
    }
    println!();
    println!(
        "  {}",
        tenue(&format!(
            "{:>3}  {:<3} {:<14} {:>9}  {:<22} {}",
            "Z", "Sím", "Nombre", "Masa", "Categoría", "Grupo/Per."
        ))
    );
    for e in lista {
        let g = e.grupo().map_or("f".to_string(), |g| g.to_string());
        println!(
            "  {:>3}  {} {:<14} {:>9}  {:<22} {}/{}",
            e.z,
            color_cat(e.cat, &format!("{:<3}", e.simbolo)),
            e.nombre,
            calc::fmt(e.masa),
            e.cat.nombre(),
            g,
            e.periodo()
        );
    }
    println!("\n  {}", tenue(&format!("{} elemento(s)", lista.len())));
    println!();
}

#[allow(clippy::type_complexity)]
pub fn comparar(lista: &[&Elemento]) {
    let props: Vec<Vec<(&str, String)>> = lista.iter().map(|e| propiedades(e)).collect();
    let etiquetas: Vec<&str> = props[0]
        .iter()
        .map(|p| p.0)
        .filter(|k| *k != "Símbolo" && *k != "Nombre")
        .collect();
    let ancho_et = etiquetas
        .iter()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(0)
        + 2;
    let anchos: Vec<usize> = (0..lista.len())
        .map(|i| {
            props[i]
                .iter()
                .map(|p| p.1.chars().count())
                .max()
                .unwrap_or(0)
                .max(lista[i].nombre.chars().count() + 5)
                + 2
        })
        .collect();
    println!();
    print!("  {:<w$}", "", w = ancho_et);
    for (i, e) in lista.iter().enumerate() {
        let cab = format!("{} ({})", e.nombre, e.simbolo);
        print!(
            "{}{}",
            color_cat(e.cat, &cab),
            " ".repeat(anchos[i].saturating_sub(cab.chars().count()))
        );
    }
    println!();
    println!(
        "  {}",
        tenue(&"─".repeat(ancho_et + anchos.iter().sum::<usize>()))
    );
    for et in etiquetas {
        print!("  {}", tenue(&format!("{et:<ancho_et$}")));
        for (i, p) in props.iter().enumerate() {
            let v = &p.iter().find(|x| x.0 == et).unwrap().1;
            print!("{v:<w$}", w = anchos[i]);
        }
        println!();
    }
    println!();
}

pub fn tabla() {
    println!();
    let mut rejilla: Vec<Vec<Option<&Elemento>>> = vec![vec![None; 18]; 10];
    for e in elements::todos() {
        let (f, c) = e.posicion();
        rejilla[f][c] = Some(e);
    }
    print!("    ");
    for g in 1..=18 {
        print!("{}", tenue(&format!("{g:^4}")));
    }
    println!();
    for (f, fila) in rejilla.iter().enumerate() {
        if f == 7 {
            println!();
            continue;
        }
        let etiqueta = if f < 7 {
            format!("{:>2}  ", f + 1)
        } else {
            "    ".to_string()
        };
        print!("{}", tenue(&etiqueta));
        for celda in fila {
            match celda {
                Some(e) if color_activo() => {
                    print!(
                        "\x1b[48;5;{};38;5;16m{:^4}\x1b[0m",
                        e.cat.color(),
                        e.simbolo
                    )
                }
                Some(e) => print!("{:^4}", e.simbolo),
                None => print!("    "),
            }
        }
        println!();
    }
    println!();
    for cat in Categoria::TODAS {
        print!("  {} ", color_cat(cat, "■"));
        print!("{}", cat.nombre());
        if cat as u8 == 4 {
            println!();
        }
    }
    println!("\n");
}

pub fn masa(c: &Calculo, formula: &str) {
    println!();
    println!("  {}  {}", negrita(formula), tenue("→"));
    println!(
        "  Masa molar: {} g/mol",
        negrita(&format!("{:.3}", c.masa_molar))
    );
    println!();
    println!(
        "  {}",
        tenue(&format!(
            "{:<4}{:>6}{:>14}{:>10}",
            "El.", "N.º", "Masa (g/mol)", "% masa"
        ))
    );
    for f in calc::composicion(c) {
        println!(
            "  {:<4}{:>6}{:>14.3}{:>9.2}%",
            elements::por_z(f.z).simbolo,
            f.cantidad,
            f.masa,
            f.porcentaje
        );
    }
    println!();
}

pub fn composicion(c: &Calculo, formula: &str) {
    println!();
    println!(
        "  Composición porcentual de {} (M = {:.3} g/mol)",
        negrita(formula),
        c.masa_molar
    );
    println!();
    for f in calc::composicion(c) {
        let e = elements::por_z(f.z);
        let barras = (f.porcentaje / 100.0 * 30.0).round() as usize;
        println!(
            "  {:<3}{:<13}{:>8.3} %  {}",
            e.simbolo,
            e.nombre,
            f.porcentaje,
            color_cat(e.cat, &"█".repeat(barras))
        );
    }
    println!();
}

pub fn conversion(c: &Calculo, formula: &str, con_particulas: bool) {
    println!();
    println!("  {}  (M = {:.3} g/mol)", negrita(formula), c.masa_molar);
    println!("  {}", tenue(&"─".repeat(40)));
    println!("  {:<24}{} g", "Masa", calc::fmt(c.gramos.unwrap()));
    println!(
        "  {:<24}{} mol",
        "Cantidad de sustancia",
        calc::fmt(c.moles.unwrap())
    );
    if con_particulas {
        println!(
            "  {:<24}{}",
            "Unidades fórmula",
            calc::fmt(c.particulas.unwrap())
        );
        println!(
            "  {:<24}{}  ({} átomos por unidad)",
            "Átomos totales",
            calc::fmt(c.atomos.unwrap()),
            c.atomos_por_unidad
        );
    }
    println!();
}
