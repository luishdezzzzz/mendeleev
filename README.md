# Mendeleev

Tabla periódica digital y herramienta de consulta química para la terminal, escrita en **Rust**.
Funciona **100 % sin conexión**: los datos de los 118 elementos van incrustados en el binario.

- Tabla periódica **interactiva** (TUI) con navegación por teclado y búsqueda.
- Ficha completa de cada elemento: masa, categoría, grupo, periodo, bloque, estado, electronegatividad, densidad, puntos de fusión/ebullición, configuración electrónica, capas y electrones de valencia.
- **Buscar** (texto y filtros) y **comparar** elementos.
- **Configuraciones electrónicas** (completa y abreviada, con las excepciones a la regla de Madelung).
- Calculadoras: **masa molar**, **moles**, **partículas/átomos** y **composición porcentual**, con soporte para paréntesis anidados e hidratos (`Ca(OH)2`, `Al2(SO4)3`, `K4[Fe(CN)6]`, `CuSO4·5H2O`).

## Instalación en Arch Linux

### Opción 1: script de instalación (recomendada)

```bash
sudo pacman -S --needed git        # si aún no lo tienes
git clone https://github.com/luishdezzzzz/mendeleev.git
cd mendeleev
./install.sh                        # instala en /usr/local/bin (pide sudo)
```

Variantes:

```bash
PREFIX=/usr ./install.sh            # instala en /usr/bin
./install.sh --user                 # instala en ~/.local/bin (sin sudo para copiar)
./install.sh --uninstall            # desinstala
```

El script instala `rust` y `base-devel` con `pacman` si hacen falta, compila en modo release e instala el binario.

### Opción 2: manual

```bash
sudo pacman -S --needed rust base-devel git
git clone https://github.com/TU_USUARIO/mendeleev.git
cd mendeleev
cargo build --release --locked
sudo install -Dm755 target/release/mendeleev /usr/local/bin/mendeleev
```

O con cargo (instala en `~/.cargo/bin`, que debe estar en tu `PATH`):

```bash
cargo install --path . --locked
```

### Opción 3: paquete de pacman (makepkg)

```bash
cd packaging/arch
makepkg -si          # compila, empaqueta e instala con pacman
```

Edita antes `url` y `maintainer` en `packaging/arch/PKGBUILD` con tu repositorio real.

### Con make

```bash
make                       # compila
sudo make install          # PREFIX=/usr/local por defecto
sudo make uninstall
```

> Requiere Rust ≥ 1.82. Si usas `rustup`, ejecuta `rustup update stable`.

## Uso

```bash
mendeleev                 # abre la tabla periódica interactiva
```

### Teclas de la TUI

| Tecla | Acción |
|---|---|
| `←↑↓→` / `h j k l` | Moverse por la tabla |
| `+` / `-` (o `n` / `p`) | Elemento siguiente / anterior |
| `/` | Buscar (símbolo, nombre, prefijo o número) y `Enter` para ir |
| `F1` `F2` `F3` o `AvPág`/`RePág` | Tabla · Calculadora · Comparar |
| Calculadora: `Tab` / `↑↓` | Cambiar campo / cambiar modo |
| `Esc` | Volver a la tabla (en la tabla: salir) |
| `q` / `Ctrl+C` | Salir |

### Comandos

```bash
mendeleev info Fe                      # ficha de un elemento (símbolo, nombre o número)
mendeleev info hidrogeno               # tolera acentos y mayúsculas
mendeleev buscar halogeno              # búsqueda por texto
mendeleev buscar -c "gas noble"        # filtro por categoría
mendeleev buscar -P 4 -e liquido       # filtros por periodo / estado
mendeleev buscar -G 17                 # filtro por grupo
mendeleev comparar Na K Rb Cs          # comparación lado a lado
mendeleev config Cu                    # configuración electrónica
mendeleev config Cu --abreviada
mendeleev tabla                        # tabla periódica coloreada en la terminal

mendeleev masa "Ca(OH)2"               # masa molar con desglose
mendeleev composicion "C6H12O6"        # % en masa
mendeleev moles H2O --gramos 36        # gramos -> moles
mendeleev moles NaCl --moles 0.5       # moles -> gramos
mendeleev particulas CO2 --gramos 44   # moles, moléculas y átomos totales
mendeleev particulas H2O -p 6.022e23   # partículas -> moles
```

Usa `NO_COLOR=1` para desactivar los colores. `mendeleev --help` y `mendeleev <comando> --help` muestran toda la ayuda.

## Estructura del proyecto

```
data/elementos.csv    Datos de los 118 elementos (editable)
src/elements.rs       Modelo de datos, grupo/periodo/bloque, búsqueda tolerante
src/config.rs         Configuraciones electrónicas (Madelung + excepciones)
src/calc.rs           Analizador de fórmulas y calculadoras
src/cli.rs            Salida en modo comandos
src/tui.rs            Interfaz interactiva (ratatui)
src/main.rs           Definición de comandos (clap)
packaging/arch/       PKGBUILD para Arch Linux
```

## Desarrollo

```bash
cargo test                 # pruebas unitarias
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Sobre los datos

- Masas atómicas: valores estándar redondeados (IUPAC); para elementos sin isótopos estables se muestra el número másico del isótopo más estable entre corchetes.
- Electronegatividad: escala de Pauling. Densidades a 20 °C (gases a 0 °C y 1 atm).
- Los datos de los elementos superpesados y algunos actínidos son estimados o desconocidos y se muestran como `—`.
- Los valores provienen de referencias estándar de química; ante un uso crítico, contrasta con fuentes oficiales (IUPAC, NIST). Las correcciones son bienvenidas vía pull request sobre `data/elementos.csv`.

## Licencia

MIT. Consulta el archivo [LICENSE](LICENSE).
