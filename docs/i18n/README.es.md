<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <b>Español</b> · <a href="../../docs/i18n/README.fr.md">Français</a> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Usa tu cuenta de Codex para crear una escena 3D editable en Blender a partir de una imagen de referencia. Recorre la escena, selecciona el objeto que quieras retocar y compara la vista de cámara con una vista libre para revisar el movimiento.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versiones para Windows</b></a> · <a href="../../docs/quickstart.md">Guía de configuración</a> · <a href="../../docs/architecture.md">Arquitectura</a> · <a href="../../docs/benchmarks/README.md">Pruebas de rendimiento</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Animación de inicio de Enargeia"></a><br><sub>Vista previa creada con el HTML y el CSS de la pantalla de inicio con el nuevo nombre · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">Descargar MP4</a></sub></p>

## ¿Por qué Enargeia?

En la retórica de la antigua Grecia, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) designaba el arte de describir una escena con tal viveza que quien la escuchaba creía verla. «La cámara roza el borde de la isla de la cocina y aparece una hilera de puertas de nogal». En Enargeia puedes combinar esa frase con una imagen de referencia, construir la escena y probar el movimiento.

## De la imagen de referencia al renderizado

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · Revisa el movimiento de cámara · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　Traza los volúmenes de la habitación**<br>
Empieza con una copia del proyecto o con uno vacío. Adjunta una referencia y describe las proporciones que quieras respetar. Comprueba la escala y la profundidad en la escena. Una sola foto deja dudas sobre las superficies ocultas.

**02　Retoca un solo objeto**<br>
Selecciona la puerta de un armario, adjunta la vista actual y pide un tono nogal más oscuro. Revisa el objeto y los cambios propuestos antes de aplicarlos. Puedes retomar el mismo hilo después de reiniciar la aplicación.

> Dale solo a la puerta seleccionada un tono de nogal más oscuro. Conserva la rugosidad, los demás materiales y la cámara sin cambios.

**03　Revisa el movimiento de cámara**<br>
Define la posición y la orientación iniciales y finales de la cámara o describe el movimiento. Ajusta la distancia focal con el deslizador y recorre la línea de tiempo para comparar el encuadre con la escena. Smooth sigue el tiempo real. Inspect frames espera a que se muestre cada fotograma.

**04　Exporta el vídeo**<br>
Comprueba los fotogramas de prueba antes de añadir una instantánea de la escena a la cola. Exporta una secuencia PNG o un vídeo H.264 sin audio en MP4 o MOV. Los cambios posteriores en la escena no afectan a la instantánea en cola.

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · Exporta el vídeo"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Crea tu primera toma

Necesitas Windows x64 con WebView2. Instala Blender por separado. Para editar con el agente, inicia sesión en el cliente local de Codex e instala MCP for Blender. El procesamiento de vídeo requiere FFmpeg con libx264 y ffprobe.

La aplicación se ejecuta en tu equipo. Cuando haces una solicitud a Codex, incluso en modo de conversación, se pueden enviar al servicio tus instrucciones, los recursos seleccionados y el contexto de la escena a través de tu cuenta. Guarda una copia de seguridad y revisa cada cambio.

La interfaz está disponible en inglés y chino simplificado. Los enlaces de idioma de arriba cambian el idioma de esta guía. Se ha verificado la integración con Codex. Queda por verificar la agrupación automática en la barra lateral del cliente oficial.

[Guía de configuración](../../docs/quickstart.md) · [Versiones para Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Arquitectura

La interfaz usa React 19 y TypeScript en Tauri 2. El código en Rust valida el destino de cada operación y gestiona la biblioteca SQLite. El proceso de Blender conectado evalúa la escena. Un proceso independiente renderiza cada instantánea de la cola.

[Arquitectura](../../docs/architecture.md) · [Notas de ingeniería](../../docs/field-notes.md) · [Compilar en Windows](../../docs/build.md) · [Tratamiento de datos](../../docs/data-handling.md)

## Pruebas de rendimiento

Prueba anterior en Windows con una RTX 3060, dos vistas de 960 × 540 y una línea de tiempo de 24 fps. En la compilación 0.1.11 RC6H2 se actualizaron 23,900 y 23,967 pares de fotogramas por segundo. Con varias tareas simultáneas, la cifra bajó a 12,667. Estas mediciones no corresponden a v1.0.0.

![Efecto de la grabación de pantalla en la primera y la segunda reproducción](../../docs/benchmarks/playback.svg)

De las 109 comprobaciones de la versión anterior, 70 se superaron, 27 seguían en curso, 6 debían repetirse, 2 fallaron y 4 quedaron bloqueadas. Persisten limitaciones al recorrer escenas grandes y al sincronizar las vistas al pausar con latencia alta.

[Pruebas de rendimiento](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [Problemas conocidos](../../docs/known-issues.md)

## Cómo contribuir · Seguridad

[Cómo contribuir](../../CONTRIBUTING.md) · [Seguridad](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

El código original independiente se distribuye bajo la licencia MIT. Los componentes de Python para Blender se distribuyen bajo GPL-3.0-or-later. Los componentes de terceros conservan sus propias condiciones. [Licencias y créditos](../../docs/licensing.md)

Proyecto independiente de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sin afiliación con la Blender Foundation ni con OpenAI.
