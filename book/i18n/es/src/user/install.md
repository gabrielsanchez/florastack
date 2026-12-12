<!-- source: f07d17e60651 -->
# Instalar FloraStack {#installing-florastack}

Cada versión de la [página de versiones](https://github.com/gabrielsanchez/florastack/releases) tiene paquetes para
Windows, macOS y Linux, la herramienta de línea de comandos por separado y un paquete de Python. Cada uno figura en el
archivo `SHA256SUMS.txt` de la versión: `sha256sum --check SHA256SUMS.txt --ignore-missing` en la carpeta de descargas
comprueba los que hayas descargado (`Get-FileHash <file>` en PowerShell muestra el hash de un archivo para compararlo a
ojo).

No necesitas GPU: FloraStack apila en la tarjeta gráfica cuando tiene una que supera una autoprueba, y en la CPU en
caso contrario. Pilas de cientos de tomas de 24 megapíxeles funcionan en un equipo con 8 GB de memoria, ya que el
apilado mantiene una sola toma en memoria a la vez y pasa su trabajo al disco más allá de un
[presupuesto de memoria](performance.md).

## Windows {#windows}

Windows 10 y 11, en x64 o Arm (`windows-x64` o `windows-arm64` en los nombres de archivo).

- **El instalador**, `FloraStack-<version>-windows-x64.msi`, pone la aplicación de escritorio y la herramienta de línea
  de comandos en `C:\Program Files\FloraStack`, añade FloraStack al menú Inicio y, si dejas activada esa opción, la
  carpeta al `PATH`, para que `florastack-cli` funcione en cualquier terminal. Instalar una versión más reciente
  sustituye a la anterior; **Configuración > Aplicaciones** la desinstala.
- **El .zip portátil** contiene los mismos archivos. Descomprímelo donde quieras y ejecuta `florastack.exe`; no se
  instala nada.

Los paquetes aún no están firmados, así que Windows SmartScreen puede advertir de que el editor es desconocido: elige
**Más información > Ejecutar de todas formas**.

La aplicación de escritorio es un programa con ventana. Si se inicia desde una terminal, vuelve enseguida y no muestra
nada, salvo que se redirija su salida (`florastack.exe --version | more`); la herramienta de línea de comandos,
`florastack-cli.exe`, es la indicada para terminales y scripts.

## macOS {#macos}

macOS 11 o posterior, tanto en Apple silicon como en Intel: `FloraStack-<version>-macos-universal.dmg` contiene una sola
aplicación para ambos. Abre el .dmg y arrastra FloraStack a Aplicaciones. La herramienta de línea de comandos está
dentro de la aplicación: `/Applications/FloraStack.app/Contents/MacOS/florastack-cli`, que puedes enlazar en tu `PATH`:

```sh
sudo ln -s /Applications/FloraStack.app/Contents/MacOS/florastack-cli /usr/local/bin/florastack-cli
```

Una versión cuya aplicación se firmó con un Developer ID y se notarizó se abre como cualquier otra aplicación. Una
compilación sin esa firma se abre la primera vez con clic derecho (o Control-clic) **> Abrir**, o con **Ajustes del
Sistema > Privacidad y seguridad > Abrir igualmente**.

La aplicación incluye libgphoto2 para el [control de la cámara](capture.md).

## Linux {#linux}

x86_64 y aarch64, en distribuciones con glibc 2.35 o posterior (Ubuntu 22.04, Debian 12, Fedora 36 y posteriores).
Elige el formato que prefiera tu sistema:

| Paquete | Instalación | Notas |
|---|---|---|
| `.deb` | `sudo apt install ./florastack_<version>_amd64.deb` | Debian, Ubuntu y sus derivadas; trae libgphoto2 para el control de la cámara |
| `.rpm` | `sudo dnf install ./florastack-<version>-1.x86_64.rpm` | Fedora, openSUSE y otras; trae libgphoto2 |
| `.flatpak` | `flatpak install --user FloraStack-<version>-linux-x86_64.flatpak` | Cualquier distribución con Flatpak; lleva su propia libgphoto2; funciona sobre el entorno de ejecución de freedesktop.org de Flathub |
| `.AppImage` | `chmod +x FloraStack-<version>-linux-x86_64.AppImage` y luego ejecútalo | Un solo archivo, no se instala nada; usa la libgphoto2 del sistema si la hay |
| `.tar.gz` | Descomprímelo y ejecuta `bin/florastack` | Los binarios con la entrada de escritorio y los iconos, para instalarlos a mano |

El Flatpak puede leer y escribir tu carpeta personal y usar la GPU y los dispositivos USB, y nada más: sin red. Para
que se pueda usar una cámara, el sistema anfitrión necesita las reglas de dispositivos de libgphoto2, que instala el
paquete `libgphoto2` de tu distribución.

En un escritorio Wayland, la aplicación funciona a través de XWayland cuando hay un servidor X disponible, porque
soltar archivos sobre una ventana nativa de Wayland aún no funciona; define `FLORASTACK_WAYLAND=1` para usar Wayland
directamente.

## Solo la herramienta de línea de comandos {#the-command-line-tool-alone}

`florastack-cli-<version>-<platform>.zip` (Windows) o `.tar.gz` (macOS, Linux) contiene la herramienta de línea de
comandos y los archivos de licencia, para servidores y scripts. [La herramienta de línea de comandos](../reference/cli.md)
(en inglés) la describe.

## Python {#python}

El paquete de Python necesita Python 3.9 o posterior; un solo wheel por plataforma sirve para todas las versiones:

```sh
python -m pip install florastack-<version>-cp39-abi3-<platform>.whl
python -c "import florastack"
```

[Automatización, MCP y Python](automation.md) muestra cómo usarlo.

## Compilar desde el código fuente {#building-from-source}

Instala [rustup](https://rustup.rs) y, en Windows, las herramientas de compilación de C++ de Visual Studio («Desarrollo
para el escritorio con C++»). En un clon del repositorio:

```sh
cargo run -p florastack --release        # the desktop app
cargo run -p florastack-cli --release -- --help
```

La cadena de herramientas está fijada en `rust-toolchain.toml`, y rustup la instala en la primera compilación, que
también descarga los crates de imagen de LightCraft que usa FloraStack. En Linux y macOS, `--features gphoto` añade el
control de la cámara integrado, con libgphoto2 instalada por tu gestor de paquetes (`sudo apt install libgphoto2-6`,
`brew install libgphoto2`). [Packaging and releasing](../dev/packaging.md) (en inglés) describe cómo se generan los
paquetes anteriores.
