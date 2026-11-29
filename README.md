# Control Remoto Roku

Aplicación de escritorio nativa para controlar dispositivos Roku a través de la red local, desarrollada en Rust utilizando `eframe` y `egui`. Cuenta con una interfaz gráfica moderna, un pad direccional personalizado dibujado por código, soporte para accesos directos a aplicaciones de streaming y reconocimiento de voz offline en español.

## Características Principales

- **Pad Direccional Personalizado:** Renderizado mediante el `painter` de `egui`, con botones en cruz y un botón central `OK` con un degradado dinámico (naranja → violeta → azul) en forma de trébol.
- **Comandos por Voz Offline:** Captura audio desde el micrófono con `cpal` y transcribe localmente en español mediante `vosk`, traduciendo frases a comandos del Roku sin depender de servicios externos.
- **Pipeline de Voz Modular:** Separa la captura/STT, el filtrado previo de ruido/repeticiones y el mapeo de comandos en submódulos dedicados.
- **Control Real (Fire-and-forget):** Envía eventos de presionado (`/keydown`) y liberación (`/keyup`) para las flechas direccionales, permitiendo mantener presionado el botón como en un control físico real.
- **Detección Automática de Aplicaciones:** Al iniciar, consulta la API del Roku (`/query/apps`) para mapear dinámicamente los IDs de las aplicaciones instaladas (adaptándose a cambios regionales, por ejemplo, HBO/Max o Spotify).
- **Gestión de Configuración:** Guarda automáticamente la última IP utilizada en `~/.config/control-remoto-roku/config.toml`.
- **Soporte de Teclado:** Se puede operar completamente desde el teclado:
  - Flechas: Navegación.
  - `Enter`: OK.
  - `Escape` o `H`: Home.
- **Diseño No Bloqueante:** Tanto las peticiones HTTP (`ureq`) como la captura de audio y el reconocimiento de voz se ejecutan en hilos independientes, evitando congelar la interfaz.

---

## Protocolo y API

La aplicación se comunica mediante el protocolo HTTP estándar de Roku sobre el puerto `8060` (IP por defecto: `192.168.0.38`):

- **Pad y Teclas:**
  - Movimiento: `POST /keydown/[Up|Down|Left|Right]` y `POST /keyup/...`
  - Selección: `POST /keypress/Select`
  - Home: `POST /keypress/Home`
- **Lanzamiento de Apps (`POST /launch/{id}`):**
  - **Netflix:** ID `12`
  - **YouTube:** ID `837`
  - **HBO / Max:** ID `61322` (con respaldo automático)
  - **Spotify:** ID de respaldo `22297`
- **Estado y Diagnóstico:**
  - Consulta el nombre del dispositivo mediante `GET /query/device-info`.
  - Muestra alertas contextuales si el Roku está apagado, la IP es incorrecta o si la opción *"Control by mobile apps"* está desactivada en el Roku (*Ajustes > Sistema > Ajustes avanzados*).

---

## Estructura del Proyecto

El crate está organizado de la siguiente manera:

- `Cargo.toml` y `build.rs`: Dependencias principales (`eframe`, `egui`, `ureq`, `cpal`, `vosk`, etc.) y descarga/vinculación automática de `libvosk` en Linux (`x86_64`).
- `assets/models/vosk-model-small-es`: Modelo acústico/de lenguaje en español utilizado por Vosk.
- `src/main.rs`: Arranque de la interfaz con `eframe`, canales de comunicación y lógica de carga/guardado de la configuración en disco.
- `src/roku.rs`: Lógica de red, manejo de IPs, teclas, IDs de aplicaciones y llamadas HTTP.
- `src/ui.rs`: Estado de la ventana, renderizado del pad vectorial, accesos directos y atajos de teclado.
- `src/voice/mod.rs`: Orquestador de voz (`VoiceManager`) que conecta el pipeline de audio con el envío de comandos.
- `src/voice/listener.rs`: Captura de entrada de audio con `cpal` y decodificación continua con `vosk`.
- `src/voice/filter.rs`: Filtrado previo al parser para descartar ruido/muletillas y evitar disparos repetidos.
- `src/voice/parser.rs`: Traducción de texto reconocido a comandos `Cmd` del Roku.

---

## Requisitos Previos

1. Tener instalado [Rust y Cargo](https://rustup.rs/).
2. Contar con el modelo de Vosk en español en `assets/models/vosk-model-small-es` (viene en la carpeta assets del proyecto).
3. Asegurarte de que tu dispositivo Roku esté encendido y en la misma red local que tu PC.
4. En tu Roku, verifica que esté habilitado el control por aplicaciones móviles (*Ajustes > Sistema > Ajustes avanzados > Control por aplicaciones móviles* configurado en **Por lo general, permitir**).
5. En Linux (PipeWire/PulseAudio), verificar que la fuente de entrada predeterminada apunte al micrófono deseado y no a un monitor de salida (`.monitor`), por ejemplo con `pactl set-default-source`.

---

## Compilación y Ejecución

1. Clona o sitúate en la carpeta raíz del proyecto.
2. Compila y ejecuta la aplicación en modo desarrollo con Cargo:
   ```bash
   cargo run