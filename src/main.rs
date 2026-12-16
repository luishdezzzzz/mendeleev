//! Mendeleev: tabla periódica digital y herramienta de consulta química para la terminal.

mod calc;
mod cli;
mod config;
mod elements;
mod tui;

use calc::Entrada;
use clap::{Args, Parser, Subcommand};
use elements::{Categoria, Elemento, Estado};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "mendeleev",
    version,
    about = "Tabla periódica interactiva y herramienta de consulta química (sin conexión)",
    long_about = "Sin argumentos abre la tabla periódica interactiva (TUI).\n\
                  Con subcomandos funciona como herramienta de línea de comandos."
)]
struct Cli {
    #[command(subcommand)]
    comando: Option<Comando>,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct Cantidad {
    /// Masa de la muestra en gramos
    #[arg(short, long)]
    gramos: Option<f64>,
    /// Cantidad de sustancia en moles
    #[arg(short, long)]
    moles: Option<f64>,
    /// Número de partículas (acepta notación científica: 6.022e23)
    #[arg(short, long)]
    particulas: Option<f64>,
}

impl Cantidad {
    fn entrada(&self) -> Entrada {
        match (self.gramos, self.moles, self.particulas) {
            (Some(g), _, _) => Entrada::Gramos(g),
            (_, Some(n), _) => Entrada::Moles(n),
            (_, _, Some(p)) => Entrada::Particulas(p),
            _ => unreachable!("clap exige una cantidad"),
        }
    }
}

#[derive(Subcommand)]
enum Comando {
    /// Abre la tabla periódica interactiva
    Tui,
    /// Muestra la ficha completa de un elemento (número, símbolo o nombre)
    Info { elemento: String },
    /// Busca elementos por texto y/o filtros
    Buscar {
        /// Texto a buscar en nombre, símbolo o categoría
        texto: Option<String>,
        /// Categoría (p. ej. "halogeno", "gas noble", "transicion")
        #[arg(short, long)]
        categoria: Option<String>,
        #[arg(short = 'P', long)]
        periodo: Option<u8>,
        #[arg(short = 'G', long)]
        grupo: Option<u8>,
        /// solido | liquido | gaseoso
        #[arg(short, long)]
        estado: Option<String>,
    },
    /// Compara dos o más elementos lado a lado
    Comparar {
        #[arg(required = true, num_args = 2..)]
        elementos: Vec<String>,
    },
    /// Configuración electrónica de un elemento
    Config {
        elemento: String,
        /// Mostrar solo la notación abreviada
        #[arg(short, long)]
        abreviada: bool,
    },
    /// Imprime la tabla periódica coloreada
    Tabla,
    /// Masa molar de un compuesto, p. ej. "Ca(OH)2" o "CuSO4·5H2O"
    Masa { formula: String },
    /// Conversión entre gramos y moles
    Moles {
        formula: String,
        #[command(flatten)]
        cantidad: Cantidad,
    },
    /// Conversión entre gramos, moles, partículas y átomos
    Particulas {
        formula: String,
        #[command(flatten)]
        cantidad: Cantidad,
    },
    /// Composición porcentual en masa
    Composicion { formula: String },
}

fn elemento(q: &str) -> Result<&'static Elemento, String> {
    elements::buscar_uno(q).ok_or_else(|| {
        let s = elements::sugerencias(q);
        if s.is_empty() {
            format!("no se encontró el elemento '{q}'")
        } else {
            let nombres: Vec<_> = s.iter().map(|e| e.nombre.as_str()).collect();
            format!(
                "no se encontró el elemento '{q}'. ¿Quisiste decir: {}?",
                nombres.join(", ")
            )
        }
    })
}

fn categoria(q: &str) -> Result<Categoria, String> {
    let q = elements::norm(q);
    Categoria::TODAS
        .into_iter()
        .find(|c| elements::norm(c.nombre()).contains(&q) && !q.is_empty())
        .ok_or_else(|| {
            let todas: Vec<_> = Categoria::TODAS.iter().map(|c| c.nombre()).collect();
            format!(
                "categoría desconocida '{q}'. Opciones: {}",
                todas.join(", ")
            )
        })
}

fn ejecutar(cmd: Option<Comando>) -> Result<(), String> {
    match cmd.unwrap_or(Comando::Tui) {
        Comando::Tui => tui::run().map_err(|e| format!("error en la terminal: {e}"))?,
        Comando::Info { elemento: q } => cli::info(elemento(&q)?),
        Comando::Config {
            elemento: q,
            abreviada,
        } => cli::configuracion(elemento(&q)?, abreviada),
        Comando::Tabla => cli::tabla(),
        Comando::Comparar { elementos } => {
            let lista: Vec<&Elemento> = elementos
                .iter()
                .map(|q| elemento(q))
                .collect::<Result<_, _>>()?;
            cli::comparar(&lista);
        }
        Comando::Buscar {
            texto,
            categoria: cat,
            periodo,
            grupo,
            estado,
        } => {
            let cat = cat.as_deref().map(categoria).transpose()?;
            let estado = match estado.as_deref() {
                Some(s) => Some(
                    Estado::desde_texto(s).ok_or("estado no válido (solido, liquido, gaseoso)")?,
                ),
                None => None,
            };
            let q = texto.as_deref().map(elements::norm).unwrap_or_default();
            let res: Vec<&Elemento> = elements::todos()
                .iter()
                .filter(|e| {
                    (q.is_empty()
                        || elements::norm(&e.nombre).contains(&q)
                        || elements::norm(&e.simbolo) == q
                        || elements::norm(e.cat.nombre()).contains(&q))
                        && cat.is_none_or(|c| e.cat == c)
                        && periodo.is_none_or(|p| e.periodo() == p)
                        && grupo.is_none_or(|g| e.grupo() == Some(g))
                        && estado.is_none_or(|s| e.estado() == s)
                })
                .collect();
            cli::buscar(&res);
        }
        Comando::Masa { formula } => cli::masa(&calc::calcular(&formula, None)?, &formula),
        Comando::Composicion { formula } => {
            cli::composicion(&calc::calcular(&formula, None)?, &formula)
        }
        Comando::Moles { formula, cantidad } => cli::conversion(
            &calc::calcular(&formula, Some(cantidad.entrada()))?,
            &formula,
            false,
        ),
        Comando::Particulas { formula, cantidad } => cli::conversion(
            &calc::calcular(&formula, Some(cantidad.entrada()))?,
            &formula,
            true,
        ),
    }
    Ok(())
}

fn main() -> ExitCode {
    // Salir en silencio si la salida se cierra (p. ej. `mendeleev tabla | head`).
    let previo = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.to_string();
        if msg.contains("Broken pipe") {
            std::process::exit(0);
        }
        previo(info);
    }));
    match ejecutar(Cli::parse().comando) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
