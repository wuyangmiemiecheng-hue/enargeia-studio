<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia es un espacio de trabajo 3D para Windows compatible con varios agentes de IA. Convierte una referencia en una escena editable de Blender con instrucciones en lenguaje natural. Revisa cada cambio, dirige la cámara y exporta el plano.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versiones para Windows</b></a> · <a href="../quickstart.md">Guía de configuración</a> · <a href="../architecture.md">Arquitectura</a> · <a href="../benchmarks/README.md">Pruebas de rendimiento</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · Animación de inicio"></a><br><sub>Animación de inicio · <a href="../media/README.md#opening">MP4</a></sub></p>

## ¿Por qué Enargeia?

En la retórica de la antigua Grecia, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) designaba el arte de describir una escena con tal viveza que quien la escuchaba creía verla. «La cámara roza el borde de la isla de la cocina y aparece una hilera de puertas de nogal». En Enargeia puedes combinar esa frase con una imagen de referencia, construir la escena y probar el movimiento.

## De la imagen de referencia al renderizado

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Captura de Enargeia 1.1 en Windows · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Captura de Enargeia 1.1 en Windows · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · Contrasta las instrucciones de rodaje con las referencias

Arrastra una carpeta o un ZIP al chat, pega archivos del Explorador con **Ctrl+V** o selecciona varios con **+**. Despliega el grupo y revisa qué archivos puede leer el agente. Puedes consultar el material antes de abrir Blender.

> Compara las distancias focales de `A/notes.txt` y `B/notes.txt`. ¿Cuál coincide con la lista de planos? Indica las dos rutas relativas y la fila que has consultado.

Revisa las fuentes debajo de la respuesta. Una vista previa o un extracto puede abarcar solo parte del archivo. Para un formato binario desconocido, pide un intervalo de bytes. [Archivos compatibles, privacidad y límites](../chat-attachments.md)

### 01 · Traza los volúmenes de la habitación

Abre el ejemplo Kitchen-A y ve al fotograma 60 en Animation. Compara la vista general con el encuadre de cámara. Puedes hacerlo sin enviar una solicitud al modelo.

Empieza con una copia del proyecto o con uno vacío. Adjunta una referencia y describe las proporciones que quieras respetar. Comprueba la escala y la profundidad en la escena. Una sola foto deja dudas sobre las superficies ocultas.

Separa las conversaciones sobre modelado y cámara. Vuelve al hilo original para seguir retocando la escena.

### 02 · Retoca un solo objeto

Selecciona la puerta de un armario alto y adjunta la vista actual. Comprueba el objeto y el alcance de la propuesta antes de aplicarla.

> Cambia únicamente la puerta seleccionada a verde oliva. Mantén las juntas, el grosor, la rugosidad y la posición de cámara.

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Comparación de los ejemplos preparados Kitchen-A y Kitchen-B. El mismo fotograma muestra los acabados de roble y verde oliva."></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Comparación de los ejemplos preparados Kitchen-A y Kitchen-B. El mismo fotograma muestra los acabados de roble y verde oliva.</sub></p>

### 03 · Revisa el movimiento de cámara

Define la posición y la orientación iniciales y finales de la cámara o describe el movimiento. Ajusta la distancia focal con el deslizador y recorre la línea de tiempo para comparar el encuadre con la escena. Smooth sigue el tiempo real. Inspect frames espera a que se muestre cada fotograma.

Antes de pedir el movimiento de cámara, borra la selección y quita los adjuntos que hagan referencia a la puerta.

> Crea otro plano. Desplaza la cámara 35 cm hacia la derecha en cinco segundos. Mantén el horizonte nivelado y la isla dentro del encuadre.

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　En Blender cambia la distancia focal sin mover la cámara. Fíjate en cómo entran y salen del encuadre los bordes de las puertas."></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　En Blender cambia la distancia focal sin mover la cámara. Fíjate en cómo entran y salen del encuadre los bordes de las puertas.</sub></p>

### 04 · Exporta el vídeo

Comprueba los fotogramas de prueba antes de añadir una instantánea de la escena a la cola. Exporta una secuencia PNG o un vídeo H.264 sin audio en MP4 o MOV. Los cambios posteriores en la escena no afectan a la instantánea en cola.

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · Exporta el vídeo"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Agentes compatibles

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — Se han probado en Windows los chats por proyecto, la edición de objetos seleccionados y la reanudación de conversaciones. La agrupación automática en la barra lateral del cliente oficial sigue sin confirmarse.
- **Claude Code** — Adaptador integrado. Inicia sesión en el cliente local, comprueba la conexión y crea una sesión de Claude Code en el historial. Confirma la cuenta y la vía de facturación antes de enviar la solicitud. Queda por verificar el flujo completo en Windows.

[Funciones y límites de cada cliente](../agent-compatibility.md)

## Crea tu primera toma

Instala WebView2 y Blender en Windows x64. Para editar con IA, inicia sesión en el cliente elegido y configura MCP for Blender. La exportación de vídeo requiere FFmpeg con libx264 y ffprobe.

En la versión 1.1, la barra de título y los botones de ventana siguen el tema claro u oscuro. En los ajustes, abre Connections y pasa a otra sección sin cerrar el panel. Desde About puedes consultar la última versión estable en GitHub.

![Controles de ventana en tema oscuro](../media/titlebar-dark.png)
![Controles de ventana en tema claro](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Captura de Enargeia 1.1 en Windows · Cambio entre Conexiones y otros ajustes"></a><br><sub>Captura de Enargeia 1.1 en Windows · Cambio entre Conexiones y otros ajustes</sub></p>

La escena se guarda localmente. Las consultas al agente, incluso en modo de conversación, pueden enviar instrucciones, recursos seleccionados y datos de la escena al proveedor. Revisa los adjuntos y conserva una copia de seguridad.

La aplicación está disponible en inglés y chino simplificado. Los enlaces superiores cambian el idioma de la guía.

[Guía de configuración](../quickstart.md) · [Versiones para Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Arquitectura

La interfaz usa React 19 y TypeScript en Tauri 2. El código en Rust valida el destino de cada operación y gestiona la biblioteca SQLite. El proceso de Blender conectado evalúa la escena. Un proceso independiente renderiza cada instantánea de la cola.

[Arquitectura](../architecture.md) · [Notas de ingeniería](../field-notes.md) · [Compilar en Windows](../build.md) · [Tratamiento de datos](../data-handling.md)

## Pruebas de rendimiento

### Reproducción en Windows · 1.0.0 → 1.1.0

En el mismo equipo, con dos vistas y sin grabación, se observaron 23,756 cambios de imagen por segundo en 1.0.0 y 23,733 en 1.1.0. Al grabar la pantalla, la cifra en 1.1.0 fue de 23,200.

![Reproducción en Windows](../benchmarks/1.1.0/dual-view.svg)

[Reproducción en Windows](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### Mediciones anteriores

Prueba anterior en Windows con una RTX 3060, dos vistas de 960 × 540 y una línea de tiempo de 24 fps. En la compilación 0.1.11 RC6H2 se actualizaron 23,900 y 23,967 pares de fotogramas por segundo. Con varias tareas simultáneas, la cifra bajó a 12,667. Los datos corresponden al entorno de pruebas y a la escena de R11.

En los primeros cinco segundos de reproducción con dos vistas, la actualización pasó de 23,4 pares de fotogramas por segundo sin grabación a 12,4 al grabar la pantalla. En un plano de cinco segundos, este intervalo refleja la primera impresión mejor que el promedio de 30 segundos.

![Los primeros cinco segundos de la reproducción inicial y la repetición](../benchmarks/opening-window.svg)

![Efecto de la grabación de pantalla en la primera y la segunda reproducción](../benchmarks/playback.svg)

El percentil 95 del intervalo entre fotogramas fue de 43,3 ms en la primera reproducción con dos vistas, 81,2 ms al grabar la pantalla y 141,7 ms durante un renderizado simultáneo. Para evaluar el ritmo del plano, prueba a detener la grabación y el renderizado en segundo plano.

![Intervalos entre fotogramas según la carga](../benchmarks/frame-pacing.svg)

De las 109 comprobaciones de la versión anterior, 70 se superaron, 27 seguían en curso, 6 debían repetirse, 2 fallaron y 4 quedaron bloqueadas. Persisten limitaciones al recorrer escenas grandes y al sincronizar las vistas al pausar con latencia alta.

[Pruebas de rendimiento](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [Problemas conocidos](../known-issues.md)

## Cómo contribuir · Seguridad

[Cómo contribuir](../../CONTRIBUTING.md) · [Seguridad](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

El código original independiente se distribuye bajo la licencia MIT. Los componentes de Python para Blender se distribuyen bajo GPL-3.0-or-later. Los componentes de terceros conservan sus propias condiciones. [Licencias y créditos](../licensing.md)

Proyecto independiente de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sin afiliación con la Blender Foundation ni con OpenAI ni con Anthropic.
