<p align="center"><img src="logo.jpeg" alt="Posturografox" width="320"></p>

# Posturografox

Posturógrafo de 4 celdas de carga: firmware para ESP32-C3 + HX711 y una
aplicación de escritorio en Rust (egui) para el análisis del centro de
presión (COP).

La app muestra el COP en un gráfico cartesiano con trazo y elipse de
confianza 95%, el desplazamiento medio-lateral / antero-posterior en el
tiempo, métricas clásicas de estabilometría, el examen guiado CTSIB, un
ejercicio de límites de estabilidad y un modo juego para rehabilitación.

Los pacientes y sus exámenes viven en la **misma base que vHIT**: las dos
aplicaciones son una suite y comparten una ficha por persona. Ver
[Pacientes](#pacientes-la-base-compartida-de-la-suite).

## Software y requisitos

Posturografox se distribuye bajo licencia **MIT** (ver [`LICENSE`](LICENSE)).
Las tablas listan lo que hace falta para compilarlo, cargarle el firmware a la
plataforma y empaquetarlo, con la licencia de cada pieza. Las licencias de los
crates salen de `cargo metadata` sobre el `Cargo.lock` de la versión 0.2.1.

### Hardware

| Componente | Cantidad | Notas |
|---|---|---|
| ESP32-C3 Super Mini | 1 | Alimenta los HX711 con 3,3 V (los GPIO no toleran 5 V) |
| Módulo HX711 (ADC de 24 bits) | 4 | Uno por celda, con SCK compartido |
| Celda de carga | 4 | Esquinas frontal/posterior × derecha/izquierda |
| Cable USB | 1 | Transporte serie a 115200 baudios |

### Sistema operativo

| Plataforma | Estado |
|---|---|
| Linux x86_64 | Compilado y probado (binario y AppImage) |
| Windows x86_64 | Compilado en CI; el instalador **no se probó** en una máquina real |
| macOS | Sin build |

### Para compilar la aplicación

| Software | Versión | Licencia | Para qué |
|---|---|---|---|
| [Rust](https://www.rust-lang.org/) (`rustc`, `cargo`, `rustfmt`, `clippy`) | estable, ≥ 1.92 (edición 2024) | MIT OR Apache-2.0 | Compilar; `rust-toolchain.toml` fija el canal estable |
| Compilador de C (GCC/Clang; MSVC Build Tools en Windows) | — | GCC: GPL-3.0 con excepción de runtime · Clang: Apache-2.0 con excepción LLVM · MSVC: propietaria de Microsoft | Compila SQLCipher y OpenSSL embebidos |
| Perl y `make` | — | Perl: GPL-1.0+ OR Artistic-1.0 · GNU Make: GPL-3.0+ | Los pide el build de OpenSSL embebido (`openssl-src`) |
| `pkg-config` | — | GPL-2.0+ | Ubica las bibliotecas de sistema en Linux |
| Bibliotecas X11 (`libx11`, `libxi`, `libxcursor`, `libxrandr`, `libxinerama`) | — | MIT/X11 | Ventanas en Linux |
| `libxkbcommon` | — | MIT | Teclado en Linux |
| `libwayland` | — | MIT | Ventanas en Wayland |
| Mesa (`libgl1-mesa-dev`) | — | MIT | OpenGL |
| `libudev` (systemd) | — | LGPL-2.1+ | Enumerar puertos serie USB en Linux |

Las herramientas de compilación no se distribuyen con el programa: sus
licencias no alcanzan al binario.

### Dependencias Rust directas (van dentro del binario)

| Crate | Versión | Licencia | Para qué |
|---|---|---|---|
| [eframe](https://crates.io/crates/eframe) | 0.35.0 | MIT OR Apache-2.0 | Ventana y bucle de la app |
| [egui](https://crates.io/crates/egui) | 0.35.0 | MIT OR Apache-2.0 | Interfaz gráfica |
| [egui_plot](https://crates.io/crates/egui_plot) | 0.36.0 | MIT OR Apache-2.0 | Gráficos del COP y series temporales |
| [egui_extras](https://crates.io/crates/egui_extras) | 0.35.0 | MIT OR Apache-2.0 | Tabla de pacientes y selector de fecha |
| [image](https://crates.io/crates/image) | 0.25.10 | MIT OR Apache-2.0 | Decodificar sprites y fondos |
| [serialport](https://crates.io/crates/serialport) | 4.10.1 | **MPL-2.0** | Comunicación serie con el ESP32 |
| [rodio](https://crates.io/crates/rodio) | 0.20.1 | MIT OR Apache-2.0 | Audio del modo juego |
| [serde](https://crates.io/crates/serde) | 1.0.229 | MIT OR Apache-2.0 | Serialización |
| [ron](https://crates.io/crates/ron) | 0.12.2 | MIT OR Apache-2.0 | Configuración e historial local |
| [display-info](https://crates.io/crates/display-info) | 0.5.9 | Apache-2.0 | Detectar monitores (segunda pantalla) |
| [rusqlite](https://crates.io/crates/rusqlite) | 0.40.2 | MIT | Base de pacientes compartida con vHIT |
| [jiff](https://crates.io/crates/jiff) | 0.2.37 | Unlicense OR MIT | Fechas, edad y hora local |
| [tempfile](https://crates.io/crates/tempfile) | 3.27.0 | MIT OR Apache-2.0 | Solo en tests |

Código C que `rusqlite` compila y embebe en el binario
(`bundled-sqlcipher-vendored-openssl`):

| Biblioteca | Licencia |
|---|---|
| [SQLCipher](https://www.zetetic.net/sqlcipher/) (Zetetic) | BSD-3-Clause |
| [SQLite](https://sqlite.org/) (base de SQLCipher) | Dominio público |
| [OpenSSL 3](https://www.openssl.org/) (criptografía de SQLCipher) | Apache-2.0 |

### Dependencias transitivas

El árbol completo tiene unos 500 crates. Casi todos son MIT, Apache-2.0 o
ambos; el resto:

| Licencia | Crates | Qué implica |
|---|---|---|
| **MPL-2.0** | `serialport`, `symphonia`, `symphonia-core`, `symphonia-bundle-mp3`, `symphonia-metadata` (estos cuatro entran por `rodio`) | Copyleft por archivo: solo obliga a publicar cambios hechos **a esos archivos**. Usarlos sin modificar no afecta la licencia MIT del resto |
| OFL-1.1 + Ubuntu Font License 1.0 | `epaint_default_fonts` (tipografías de egui) | Las fuentes se pueden empaquetar; no se pueden vender sueltas |
| BSD-2-Clause / BSD-3-Clause | `ogg`, `tiny-skia`, `arrayref`, `encoding_rs`, entre otros | Conservar el aviso de copyright |
| Unicode-3.0 | `icu_*`, `zerovec`, etc. | Conservar el aviso |
| Zlib, ISC, BSL-1.0, CC0-1.0 | `libloading`, `clipboard-win`, `hexf-parse`, etc. | Permisivas |
| Duales con opción GPL/LGPL | `self_cell` (Apache-2.0 OR GPL-2.0), `unescaper` (MIT OR GPL-3.0), `r-efi` (MIT OR Apache-2.0 OR LGPL-2.1+) | Se toma la opción permisiva; no arrastran GPL |

Para regenerar el inventario después de actualizar dependencias:

```bash
cd rust
cargo metadata --format-version 1 | python3 -c "import json,sys,collections; \
d=json.load(sys.stdin); c=collections.Counter(p['license'] for p in d['packages']); \
[print(n, l) for l, n in c.most_common()]"
```

### Firmware

| Software | Licencia | Para qué |
|---|---|---|
| [Arduino IDE 2](https://www.arduino.cc/en/software) (o `arduino-cli`) | AGPL-3.0 (`arduino-cli`: GPL-3.0) | Compilar y cargar el sketch |
| [Arduino core para ESP32](https://github.com/espressif/arduino-esp32) (Espressif) | LGPL-2.1 | `Arduino.h` y `Preferences.h` (calibración en NVS) |
| [ESP-IDF](https://github.com/espressif/esp-idf) (base del core) | Apache-2.0 | Lo trae el core |

El sketch no usa biblioteca de HX711: los cuatro se leen a mano con un reloj
común. En el IDE hay que activar *USB CDC On Boot: Enabled*.

### Empaquetado y CI

| Software | Licencia | Para qué |
|---|---|---|
| [linuxdeploy](https://github.com/linuxdeploy/linuxdeploy) | MIT | Armar el AppImage |
| [appimagetool](https://github.com/AppImage/appimagetool) (lo usa linuxdeploy) | MIT | Ídem |
| [Inno Setup 6](https://jrsoftware.org/isinfo.php) | Licencia propia de Inno Setup (gratuita, permite uso comercial) | Instalador de Windows |
| `actions/checkout`, `actions/upload-artifact`, `actions/download-artifact` | MIT | CI en GitHub Actions |
| `dtolnay/rust-toolchain` | MIT OR Apache-2.0 | Ídem |
| `Swatinem/rust-cache` | LGPL-3.0 | Ídem (solo corre en CI, no se distribuye) |
| `softprops/action-gh-release` | MIT | Publicar el release |

### Arte y audio del juego

Todo va embebido en el binario.

| Recurso | Licencia | Créditos |
|---|---|---|
| Música y efectos (`rust/assets/musica/*.ogg`) | CC-BY 4.0 y CC0 1.0, según el archivo | Autor, fuente y licencia de cada uno en [`rust/assets/musica/CREDITOS.txt`](rust/assets/musica/CREDITOS.txt). Los CC-BY 4.0 exigen atribución: ese archivo tiene que viajar con el programa |
| Sprites y fondos (`rust/assets/*.png`, `*.jpeg`) | MIT, igual que el proyecto | Obra propia de Nicolás Baier Quezada |

## Compilar y ejecutar

```bash
cd rust
cargo run --release
```

Dependencias de sistema en Linux (Debian/Ubuntu):

```bash
sudo apt-get install -y libx11-dev libxi-dev libxcursor-dev libxrandr-dev \
  libxinerama-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
  libudev-dev pkg-config
```

Sin la plataforma a mano:

```bash
cargo run --release -- --simular
```

Genera muestras sintéticas con el mismo formato que el firmware. La app lo
marca como "⚠ Simulado": no sirve como registro clínico.

### Segunda pantalla

Si hay más de un monitor conectado, el modo juego se abre en su propia ventana
sobre la pantalla que **no** está usando el evaluador: el paciente ve el juego a
pantalla completa mientras la ventana principal sigue mostrando el COP y las
métricas. Un botón abajo a la izquierda del juego lo pasa al otro monitor, y la
tarjeta "JUEGO" de la vista clínica dice en cuál está y permite cerrarlo.

Con un solo monitor el juego ocupa la ventana principal, como siempre.

```bash
cargo run --release -- --simular --juego   # arranca directo en el modo juego
POSTUROGRAFOX_PANTALLAS=2 cargo run --release -- --simular --juego
```

La variable `POSTUROGRAFOX_PANTALLAS` parte la pantalla real en esa cantidad de
monitores de mentira. Sirve para probar el modo de dos pantallas en una máquina
que tiene una sola.

Para desarrollo:

```bash
cargo test          # tests de estabilometría, límites y exportación
cargo clippy --all-targets
cargo fmt
```

## Pacientes: la base compartida de la suite

El botón **👥 Pacientes** abre la ficha, el historial y la evolución del
paciente. Es el mismo sistema de gestión que usa
[vHIT](../vhit-wout-google), conectado a la **misma base de datos**: un
paciente dado de alta en un equipo aparece en el otro, con su ficha, su fecha
de nacimiento y sus notas. Lo que no se mezcla son los exámenes: vHIT lista
sus impulsos y Posturografox sus ensayos de equilibrio, colgados de la misma
persona.

- **Dónde está la base.** `vhit.sqlite`, por defecto en
  `~/.local/share/vhit` (`%APPDATA%\vhit` en Windows), que es la carpeta de
  vHIT. Se puede cambiar desde la ventana (⚙ → *Dónde está la base*); lo
  único que hay que hacer es que los dos programas apunten al mismo lugar.
  La elección queda en `almacenamiento.ron`, en la carpeta de datos de la
  app.
- **Cifrado.** SQLCipher AES-256 por defecto. La frase de paso se pide al
  abrir la base, no al arrancar el programa: probar el equipo, calibrar
  celdas o jugar un rato no deberían exigir escribirla. No se guarda en
  ningún lado, así que si se pierde los datos no se recuperan. Es la frase de
  la base: la misma que abre vHIT.
- **Qué se archiva.** Cada ensayo cerrado, cada partida y cada examen de
  límites se guardan solos en la ficha del paciente elegido, con **la
  configuración exacta con la que se midieron** (tamaño de plataforma,
  filtro, duración), la versión de la app y el **COP crudo**. Por eso un
  examen viejo se puede volver a mirar tal como se vio ese día, sin
  repetírselo a nadie.
- **Sin base abierta el programa funciona igual.** Sigue midiendo, exportando
  CSV, imprimiendo informes y archivando en el historial local
  (`historial.ronl`). La base es el registro clínico; el historial local es el
  archivo que no necesita frase de paso.

Las reglas de la convivencia de las dos aplicaciones en un mismo archivo
—qué tabla es un contrato, qué pasa al borrar un paciente, qué versión de
SQLCipher— están en [`vhit-wout-google/SUITE.md`](../vhit-wout-google/SUITE.md).

## Firmware

El ESP32 imprime por serie, a 115200 baudios, líneas CSV `fd,fi,bd,bi`
(frontal/posterior, derecha/izquierda). Ver `firmware/posturografox` para
el sketch y `firmware/BLUETOOTH.md` para el plan de transmisión inalámbrica.

Al conectar, la app busca sola el puerto: le manda `i` a cada puerto USB y
se queda con el que responde `# POSTUROGRAFOX,1`.

## Releases

Al pushear un tag `vX.Y.Z` se compila y se publica un release con ese nombre
(ver Actions). Cada release trae, por plataforma:

| Archivo | Para qué |
|---|---|
| `Posturografox-X.Y.Z-x86_64.AppImage` | Linux: se le da permiso de ejecución y corre, sin instalar nada |
| `Posturografox-X.Y.Z-windows-setup.exe` | Windows: instalador con accesos directos y desinstalador |
| `posturografox-linux` / `posturografox-windows.exe` | El binario suelto, para probar una versión sin instalar |

El AppImage existe porque el binario suelto queda atado a la glibc de la máquina
que lo compiló y falla en distros más viejas. El instalador, porque un `.exe`
pelado no deja acceso directo ni se desinstala. Los detalles y lo que falta
—empezando por la firma de código en Windows— están en
[`packaging/README.md`](packaging/README.md).

## Estado

El plan de trabajo vigente está en [ROADMAP.md](ROADMAP.md).
