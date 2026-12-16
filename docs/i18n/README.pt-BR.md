<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="../../docs/i18n/README.zh-CN.md">简体中文</a> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <a href="../../docs/i18n/README.fr.md">Français</a> · <b>Português (BR)</b> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Use sua conta do Codex para criar uma cena 3D editável no Blender a partir de uma imagem de referência. Explore o ambiente, selecione o objeto que deseja ajustar e compare a vista da câmera com uma vista livre para conferir o movimento.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versões para Windows</b></a> · <a href="../../docs/quickstart.md">Guia de configuração</a> · <a href="../../docs/architecture.md">Arquitetura</a> · <a href="../../docs/benchmarks/README.md">Testes de desempenho</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Animação de abertura do Enargeia"></a><br><sub>Prévia gerada a partir do HTML e do CSS da tela de abertura com o novo nome · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">Baixar MP4</a></sub></p>

## Por que Enargeia?

Na retórica da Grécia antiga, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) era a qualidade de uma descrição tão vívida que o ouvinte quase via a cena. “A câmera passa rente à borda da ilha da cozinha e revela uma fileira de portas de nogueira.” No Enargeia, você pode combinar essa frase com uma imagem de referência, montar a cena e experimentar o movimento.

## Da referência à renderização

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · Confira o movimento da câmera · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　Esboce os volumes do ambiente**<br>
Comece com uma cópia do projeto ou com um projeto vazio. Anexe uma referência e descreva as proporções mais importantes. Confira a escala e a profundidade na cena. Uma única foto deixa dúvidas sobre as superfícies ocultas.

**02　Ajuste um único objeto**<br>
Selecione uma porta de armário, anexe a vista atual e peça um tom de nogueira mais escuro. Confira o objeto e as alterações propostas antes de aplicá-las. Você pode retomar a mesma conversa depois de reiniciar o aplicativo.

> Aplique um tom de nogueira mais escuro apenas à porta de armário selecionada. Mantenha a rugosidade, os outros materiais e a câmera sem alterações.

**03　Confira o movimento da câmera**<br>
Defina a posição e a orientação da câmera no início e no fim da tomada ou descreva o movimento. Arraste o controle de distância focal e percorra a linha do tempo para comparar o enquadramento com a cena. Smooth acompanha o tempo real. Inspect frames aguarda a exibição de cada quadro.

**04　Exporte o vídeo**<br>
Confira os quadros de teste antes de colocar uma cópia do estado atual da cena na fila de renderização. Exporte uma sequência PNG ou um vídeo H.264 sem áudio em MP4 ou MOV. Alterações posteriores na cena não afetam a cópia na fila.

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · Exporte o vídeo"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Crie sua primeira tomada

É necessário usar Windows x64 com WebView2. Instale o Blender separadamente. Para editar com o agente, entre na sua conta no cliente local do Codex e instale o MCP for Blender. O processamento de vídeo requer FFmpeg com libx264 e ffprobe.

O aplicativo é executado no seu computador. Mesmo no modo de discussão, as solicitações ao Codex podem enviar suas instruções, os arquivos selecionados e o contexto da cena ao serviço pela sua conta. Mantenha uma cópia de segurança e confira cada alteração.

A interface está disponível em inglês e chinês simplificado. Os links de idioma acima mudam o idioma deste guia. A integração com o Codex foi verificada. O agrupamento automático na barra lateral do cliente oficial ainda não foi verificado.

[Guia de configuração](../../docs/quickstart.md) · [Versões para Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Arquitetura

A interface usa React 19 e TypeScript no Tauri 2. O código em Rust verifica o alvo de cada operação e gerencia a biblioteca SQLite. O processo conectado do Blender avalia a cena. Um processo separado renderiza cada cópia da cena na fila.

[Arquitetura](../../docs/architecture.md) · [Notas de engenharia](../../docs/field-notes.md) · [Compilar no Windows](../../docs/build.md) · [Tratamento de dados](../../docs/data-handling.md)

## Testes de desempenho

Teste anterior no Windows com uma RTX 3060, duas vistas de 960 × 540 e linha do tempo de 24 fps. A versão 0.1.11 RC6H2 atualizou 23,900 e 23,967 pares de quadros por segundo. Com várias tarefas simultâneas, a taxa caiu para 12,667. Esses dados não foram medidos na v1.0.0.

![Efeito da gravação de tela na primeira e na segunda reprodução](../../docs/benchmarks/playback.svg)

Das 109 verificações da versão anterior, 70 passaram, 27 estavam em andamento, 6 precisavam ser repetidas, 2 falharam e 4 estavam bloqueadas. Ainda há limitações na navegação em cenas grandes e na sincronização das vistas ao pausar com alta latência.

[Testes de desempenho](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [Problemas conhecidos](../../docs/known-issues.md)

## Como contribuir · Segurança

[Como contribuir](../../CONTRIBUTING.md) · [Segurança](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

O código original independente usa a licença MIT. Os componentes Python do Blender incluídos no projeto usam a GPL-3.0-or-later. Os componentes de terceiros mantêm suas próprias condições. [Licenças e créditos](../../docs/licensing.md)

Projeto independente de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sem vínculo com a Blender Foundation ou a OpenAI.
