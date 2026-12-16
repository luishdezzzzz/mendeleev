//! Interfaz de terminal interactiva (ratatui): tabla periódica, calculadora y comparador.

use crate::calc::{self, Entrada};
use crate::cli::propiedades;
use crate::elements::{self, Elemento};
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    DefaultTerminal, Frame,
};
use std::io;

const MODOS: [&str; 4] = [
    "Masa molar",
    "Gramos → moles",
    "Moles → gramos",
    "Partículas → moles",
];

struct App {
    tab: usize,
    z: u8,
    buscando: bool,
    busqueda: String,
    aviso: String,
    formula: String,
    cantidad: String,
    modo: usize,
    foco: usize,
    comparar: String,
    salir: bool,
    rejilla: Vec<Vec<Option<u8>>>,
}

pub fn run() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let r = App::nueva().bucle(&mut terminal);
    ratatui::restore();
    r
}

impl App {
    fn nueva() -> Self {
        let mut rejilla = vec![vec![None; 18]; 10];
        for e in elements::todos() {
            let (f, c) = e.posicion();
            rejilla[f][c] = Some(e.z);
        }
        App {
            tab: 0,
            z: 1,
            buscando: false,
            busqueda: String::new(),
            aviso: String::new(),
            formula: "H2SO4".into(),
            cantidad: "10".into(),
            modo: 0,
            foco: 0,
            comparar: "Fe Cu Au".into(),
            salir: false,
            rejilla,
        }
    }

    fn bucle(&mut self, t: &mut DefaultTerminal) -> io::Result<()> {
        while !self.salir {
            t.draw(|f| self.dibujar(f))?;
            if let Event::Key(k) = event::read()? {
                if k.kind == KeyEventKind::Press {
                    self.tecla(k);
                }
            }
        }
        Ok(())
    }

    fn mover(&mut self, df: i32, dc: i32) {
        let (f, c) = elements::por_z(self.z).posicion();
        let (mut f, mut c) = (f as i32, c as i32);
        loop {
            f += df;
            c += dc;
            if !(0..10).contains(&f) || !(0..18).contains(&c) {
                return;
            }
            if let Some(z) = self.rejilla[f as usize][c as usize] {
                self.z = z;
                return;
            }
        }
    }

    fn tecla(&mut self, k: KeyEvent) {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            self.salir = true;
            return;
        }
        match k.code {
            KeyCode::F(n @ 1..=3) => {
                self.tab = n as usize - 1;
                return;
            }
            KeyCode::PageDown => {
                self.tab = (self.tab + 1) % 3;
                return;
            }
            KeyCode::PageUp => {
                self.tab = (self.tab + 2) % 3;
                return;
            }
            _ => {}
        }
        match self.tab {
            0 => self.tecla_tabla(k.code),
            1 => self.tecla_calc(k.code),
            _ => self.tecla_comparar(k.code),
        }
    }

    fn tecla_tabla(&mut self, c: KeyCode) {
        if self.buscando {
            match c {
                KeyCode::Esc => self.buscando = false,
                KeyCode::Enter => {
                    match elements::buscar_uno(&self.busqueda) {
                        Some(e) => {
                            self.z = e.z;
                            self.aviso.clear();
                        }
                        None => self.aviso = format!("Sin resultados para '{}'", self.busqueda),
                    }
                    self.buscando = false;
                    self.busqueda.clear();
                }
                KeyCode::Backspace => {
                    self.busqueda.pop();
                }
                KeyCode::Char(ch) => self.busqueda.push(ch),
                _ => {}
            }
            return;
        }
        self.aviso.clear();
        match c {
            KeyCode::Char('q') | KeyCode::Esc => self.salir = true,
            KeyCode::Char('/') => self.buscando = true,
            KeyCode::Left | KeyCode::Char('h') => self.mover(0, -1),
            KeyCode::Right | KeyCode::Char('l') => self.mover(0, 1),
            KeyCode::Up | KeyCode::Char('k') => self.mover(-1, 0),
            KeyCode::Down | KeyCode::Char('j') => self.mover(1, 0),
            KeyCode::Char('+') | KeyCode::Char('n') => self.z = (self.z % 118) + 1,
            KeyCode::Char('-') | KeyCode::Char('p') => {
                self.z = if self.z == 1 { 118 } else { self.z - 1 }
            }
            KeyCode::Home => self.z = 1,
            KeyCode::End => self.z = 118,
            _ => {}
        }
    }

    fn tecla_calc(&mut self, c: KeyCode) {
        let campo = if self.foco == 0 {
            &mut self.formula
        } else {
            &mut self.cantidad
        };
        match c {
            KeyCode::Esc => self.tab = 0,
            KeyCode::Tab | KeyCode::BackTab => self.foco = 1 - self.foco,
            KeyCode::Up => self.modo = (self.modo + 3) % 4,
            KeyCode::Down => self.modo = (self.modo + 1) % 4,
            KeyCode::Backspace => {
                campo.pop();
            }
            KeyCode::Char(ch) => campo.push(ch),
            _ => {}
        }
    }

    fn tecla_comparar(&mut self, c: KeyCode) {
        match c {
            KeyCode::Esc => self.tab = 0,
            KeyCode::Backspace => {
                self.comparar.pop();
            }
            KeyCode::Char(ch) => self.comparar.push(ch),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- dibujo

    fn dibujar(&self, f: &mut Frame) {
        let [cab, cuerpo, pie] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(f.area());
        let tabs = Tabs::new(["F1 Tabla periódica", "F2 Calculadora", "F3 Comparar"])
            .select(self.tab)
            .block(Block::bordered().title(" Mendeleev "))
            .highlight_style(Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED))
            .divider("│");
        f.render_widget(tabs, cab);
        match self.tab {
            0 => self.vista_tabla(f, cuerpo),
            1 => self.vista_calc(f, cuerpo),
            _ => self.vista_comparar(f, cuerpo),
        }
        let ayuda = match self.tab {
            0 if self.buscando => format!(" Buscar: {}█   (Enter: ir · Esc: cancelar)", self.busqueda),
            0 if !self.aviso.is_empty() => format!(" {}", self.aviso),
            0 => " ←↑↓→/hjkl mover · / buscar · +/- siguiente/anterior · AvPág/RePág cambiar pestaña · q salir".into(),
            1 => " Tab cambiar campo · ↑/↓ modo · Esc volver · F1-F3 pestañas · Ctrl+C salir".into(),
            _ => " Escribe símbolos, nombres o números separados por espacios · Esc volver".into(),
        };
        f.render_widget(
            Paragraph::new(ayuda).style(Style::new().fg(Color::DarkGray)),
            pie,
        );
    }

    fn vista_tabla(&self, f: &mut Frame, area: Rect) {
        let ancho = area.width >= 112;
        let [a_tabla, a_det] = if ancho {
            Layout::horizontal([Constraint::Length(78), Constraint::Min(0)]).areas(area)
        } else {
            Layout::vertical([Constraint::Length(12), Constraint::Min(0)]).areas(area)
        };

        let mut lineas: Vec<Line> = Vec::new();
        let mut cab = vec![Span::raw("    ")];
        for g in 1..=18 {
            cab.push(Span::styled(
                format!("{g:^4}"),
                Style::new().fg(Color::DarkGray),
            ));
        }
        lineas.push(Line::from(cab));
        for (fi, fila) in self.rejilla.iter().enumerate() {
            let etiqueta = if fi < 7 {
                format!("{:>2}  ", fi + 1)
            } else {
                "    ".into()
            };
            let mut spans = vec![Span::styled(etiqueta, Style::new().fg(Color::DarkGray))];
            for celda in fila {
                spans.push(match celda {
                    Some(z) => {
                        let e = elements::por_z(*z);
                        let mut st = Style::new()
                            .bg(Color::Indexed(e.cat.color()))
                            .fg(Color::Indexed(16));
                        if *z == self.z {
                            st = Style::new()
                                .bg(Color::White)
                                .fg(Color::Indexed(e.cat.color()))
                                .add_modifier(
                                    Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED,
                                );
                        }
                        Span::styled(format!("{:^4}", e.simbolo), st)
                    }
                    None => Span::raw("    "),
                });
            }
            lineas.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(lineas), a_tabla);

        let e = elements::por_z(self.z);
        let bloque = Block::default()
            .borders(Borders::ALL)
            .title(format!(" {} · {} · {} ", e.z, e.simbolo, e.nombre))
            .border_style(Style::new().fg(Color::Indexed(e.cat.color())));
        let interior = bloque.inner(a_det);
        f.render_widget(bloque, a_det);
        let props: Vec<(&str, String)> = propiedades(e).into_iter().skip(3).collect();
        let columnas = if ancho { 1 } else { 2 };
        let por_col = props.len().div_ceil(columnas);
        let areas = Layout::horizontal(vec![Constraint::Ratio(1, columnas as u32); columnas])
            .split(interior);
        for (i, chunk) in props.chunks(por_col).enumerate() {
            let ls: Vec<Line> = chunk
                .iter()
                .map(|(k, v)| {
                    Line::from(vec![
                        Span::styled(format!("{k:<21}"), Style::new().fg(Color::DarkGray)),
                        Span::raw(v.clone()),
                    ])
                })
                .collect();
            f.render_widget(Paragraph::new(ls), areas[i]);
        }
    }

    fn campo(&self, f: &mut Frame, area: Rect, titulo: &str, texto: &str, foco: bool) {
        let estilo = if foco {
            Style::new().fg(Color::Cyan)
        } else {
            Style::new()
        };
        f.render_widget(
            Paragraph::new(texto.to_string()).block(
                Block::bordered()
                    .title(titulo.to_string())
                    .border_style(estilo),
            ),
            area,
        );
        if foco {
            let x = area.x + 1 + texto.chars().count() as u16;
            f.set_cursor_position(Position::new(
                x.min(area.right().saturating_sub(2)),
                area.y + 1,
            ));
        }
    }

    fn vista_calc(&self, f: &mut Frame, area: Rect) {
        let [a_f, a_c, a_m, a_r] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        self.campo(
            f,
            a_f,
            " Fórmula (p. ej. Ca(OH)2, CuSO4·5H2O) ",
            &self.formula,
            self.foco == 0,
        );
        let (tit, activo) = match self.modo {
            0 => (" Cantidad (no se usa en este modo) ", false),
            1 => (" Cantidad en gramos ", true),
            2 => (" Cantidad en moles ", true),
            _ => (" Número de partículas (p. ej. 6.022e23) ", true),
        };
        self.campo(f, a_c, tit, &self.cantidad, self.foco == 1 && activo);
        let mut modos = vec![Span::raw(" Modo: ")];
        for (i, m) in MODOS.iter().enumerate() {
            let st = if i == self.modo {
                Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::new().fg(Color::DarkGray)
            };
            modos.push(Span::styled(format!(" {m} "), st));
        }
        f.render_widget(Paragraph::new(Line::from(modos)), a_m);

        let ls = self.resultado_calc();
        f.render_widget(
            Paragraph::new(ls).block(Block::bordered().title(" Resultado ")),
            a_r,
        );
    }

    fn resultado_calc(&self) -> Vec<Line<'static>> {
        let error = |m: String| vec![Line::styled(format!(" ✗ {m}"), Style::new().fg(Color::Red))];
        let entrada = match self.modo {
            0 => None,
            m => match self.cantidad.trim().replace(',', ".").parse::<f64>() {
                Ok(v) => Some(match m {
                    1 => Entrada::Gramos(v),
                    2 => Entrada::Moles(v),
                    _ => Entrada::Particulas(v),
                }),
                Err(_) => return error("cantidad no válida".into()),
            },
        };
        let c = match calc::calcular(&self.formula, entrada) {
            Ok(c) => c,
            Err(m) => return error(m),
        };
        let neg = Style::new().add_modifier(Modifier::BOLD);
        let tenue = Style::new().fg(Color::DarkGray);
        let mut ls = vec![
            Line::from(vec![
                Span::raw(" Masa molar: "),
                Span::styled(format!("{:.3} g/mol", c.masa_molar), neg),
            ]),
            Line::raw(""),
            Line::styled(
                format!(
                    " {:<5}{:>6}{:>15}{:>10}",
                    "El.", "N.º", "Masa (g/mol)", "% masa"
                ),
                tenue,
            ),
        ];
        for fila in calc::composicion(&c) {
            let e = elements::por_z(fila.z);
            ls.push(Line::from(vec![
                Span::styled(
                    format!(" {:<5}", e.simbolo),
                    Style::new().fg(Color::Indexed(e.cat.color())),
                ),
                Span::raw(format!(
                    "{:>6}{:>15.3}{:>9.2}%",
                    fila.cantidad, fila.masa, fila.porcentaje
                )),
            ]));
        }
        if let (Some(g), Some(n), Some(p), Some(a)) = (c.gramos, c.moles, c.particulas, c.atomos) {
            ls.push(Line::raw(""));
            ls.push(Line::raw(format!(
                " Masa:               {} g",
                calc::fmt(g)
            )));
            ls.push(Line::raw(format!(
                " Cantidad:           {} mol",
                calc::fmt(n)
            )));
            ls.push(Line::raw(format!(" Unidades fórmula:   {}", calc::fmt(p))));
            ls.push(Line::raw(format!(
                " Átomos totales:     {}  ({} por unidad)",
                calc::fmt(a),
                c.atomos_por_unidad
            )));
        }
        ls
    }

    #[allow(clippy::type_complexity)]
    fn vista_comparar(&self, f: &mut Frame, area: Rect) {
        let [a_i, a_t] = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(area);
        self.campo(f, a_i, " Elementos a comparar ", &self.comparar, true);

        let mut elementos: Vec<&Elemento> = Vec::new();
        let mut no_encontrados: Vec<&str> = Vec::new();
        for tok in self
            .comparar
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|t| !t.is_empty())
        {
            match elements::buscar_uno(tok) {
                Some(e) if !elementos.iter().any(|x| x.z == e.z) => elementos.push(e),
                Some(_) => {}
                None => no_encontrados.push(tok),
            }
        }
        let titulo = if no_encontrados.is_empty() {
            " Comparación ".to_string()
        } else {
            format!(
                " Comparación — no encontrados: {} ",
                no_encontrados.join(", ")
            )
        };
        let bloque = Block::bordered().title(titulo);
        if elementos.is_empty() {
            f.render_widget(
                Paragraph::new(" Escribe al menos un elemento.").block(bloque),
                a_t,
            );
            return;
        }
        let props: Vec<Vec<(&str, String)>> = elementos.iter().map(|e| propiedades(e)).collect();
        let cabecera = Row::new(
            std::iter::once(Cell::from("")).chain(elementos.iter().map(|e| {
                Cell::from(format!("{} ({})", e.nombre, e.simbolo)).style(
                    Style::new()
                        .fg(Color::Indexed(e.cat.color()))
                        .add_modifier(Modifier::BOLD),
                )
            })),
        );
        let filas: Vec<Row> = (0..props[0].len())
            .filter(|&i| !matches!(props[0][i].0, "Símbolo" | "Nombre"))
            .map(|i| {
                Row::new(
                    std::iter::once(
                        Cell::from(props[0][i].0).style(Style::new().fg(Color::DarkGray)),
                    )
                    .chain(props.iter().map(|p| Cell::from(p[i].1.clone()))),
                )
            })
            .collect();
        let mut anchos = vec![Constraint::Length(21)];
        anchos.extend(elementos.iter().map(|_| Constraint::Min(16)));
        f.render_widget(
            Table::new(filas, anchos).header(cabecera).block(bloque),
            a_t,
        );
    }
}
