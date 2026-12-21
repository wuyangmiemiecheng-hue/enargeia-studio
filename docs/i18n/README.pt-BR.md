<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (BR)</b> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia é um ambiente de criação 3D para Windows compatível com diferentes agentes de IA. Use uma referência e instruções em linguagem natural para montar uma cena editável no Blender. Confira as alterações, planeje o movimento de câmera e exporte a tomada.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Versões para Windows</b></a> · <a href="../quickstart.md">Guia de configuração</a> · <a href="../architecture.md">Arquitetura</a> · <a href="../benchmarks/README.md">Testes de desempenho</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · Animação de abertura"></a><br><sub>Animação de abertura · <a href="../media/README.md#opening">MP4</a></sub></p>

## Por que Enargeia?

Na retórica da Grécia antiga, [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) era a qualidade de uma descrição tão vívida que o ouvinte quase via a cena. “A câmera passa rente à borda da ilha da cozinha e revela uma fileira de portas de nogueira.” No Enargeia, você pode combinar essa frase com uma imagem de referência, montar a cena e experimentar o movimento.

## Da referência à renderização

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Captura do Enargeia 1.1 no Windows · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Captura do Enargeia 1.1 no Windows · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · Confira as instruções de filmagem com o material de referência

Arraste uma pasta ou um ZIP para o chat, cole arquivos do Explorador de Arquivos com **Ctrl+V** ou selecione vários arquivos com **+**. Expanda o grupo e confira quais itens o agente pode ler. Você pode tirar dúvidas sobre o material antes de abrir o Blender.

> Compare as distâncias focais em `A/notes.txt` e `B/notes.txt`. Qual delas corresponde à lista de planos? Indique os dois caminhos relativos e a linha da tabela que você consultou.

Confira as fontes abaixo da resposta. Uma prévia ou um trecho pode mostrar apenas parte do arquivo. Para um formato binário desconhecido, peça um intervalo de bytes. [Arquivos compatíveis, privacidade e limites](../chat-attachments.md)

### 01 · Esboce os volumes do ambiente

Abra o exemplo Kitchen-A e vá até o quadro 60 em Animation. Compare a vista geral com o enquadramento da câmera. Essa etapa dispensa o uso do modelo.

Comece com uma cópia do projeto ou com um projeto vazio. Anexe uma referência e descreva as proporções mais importantes. Confira a escala e a profundidade na cena. Uma única foto deixa dúvidas sobre as superfícies ocultas.

Separe as conversas sobre modelagem e câmera. Volte à conversa original para continuar ajustando a cena.

### 02 · Ajuste um único objeto

Selecione a porta de um armário alto e anexe a vista atual. Confira o objeto e o alcance da proposta antes de aplicá-la.

> Mude apenas a porta selecionada para verde-oliva. Preserve as folgas, a espessura, a rugosidade e a posição da câmera.

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Comparação dos exemplos preparados Kitchen-A e Kitchen-B. O mesmo quadro mostra os acabamentos em carvalho e verde-oliva."></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Comparação dos exemplos preparados Kitchen-A e Kitchen-B. O mesmo quadro mostra os acabamentos em carvalho e verde-oliva.</sub></p>

### 03 · Confira o movimento da câmera

Defina a posição e a orientação da câmera no início e no fim da tomada ou descreva o movimento. Arraste o controle de distância focal e percorra a linha do tempo para comparar o enquadramento com a cena. Smooth acompanha o tempo real. Inspect frames aguarda a exibição de cada quadro.

Antes de solicitar o movimento de câmera, desmarque os objetos e remova os anexos específicos da porta.

> Crie outra tomada. Mova a câmera 35 cm para a direita em cinco segundos. Mantenha o horizonte nivelado e a ilha dentro do enquadramento.

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Variação da distância focal no Blender com a câmera fixa. Observe como as bordas das portas entram e saem do quadro."></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Variação da distância focal no Blender com a câmera fixa. Observe como as bordas das portas entram e saem do quadro.</sub></p>

### 04 · Exporte o vídeo

Confira os quadros de teste antes de colocar uma cópia do estado atual da cena na fila de renderização. Exporte uma sequência PNG ou um vídeo H.264 sem áudio em MP4 ou MOV. Alterações posteriores na cena não afetam a cópia na fila.

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · Exporte o vídeo"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## Agentes compatíveis

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — As conversas por projeto, a edição de um objeto selecionado e a retomada de uma conversa foram testadas no Windows. A organização automática na barra lateral do cliente oficial ainda precisa ser verificada.
- **Claude Code** — Adaptador integrado. Entre no cliente local, verifique a conexão e abra uma sessão do Claude Code no histórico. Confirme a conta e a forma de cobrança antes de enviar. A validação do fluxo completo no Windows continua pendente.

[Recursos e limites de cada cliente](../agent-compatibility.md)

## Crie sua primeira tomada

Instale o WebView2 e o Blender no Windows x64. Para editar com IA, entre no cliente escolhido e configure o MCP for Blender. A exportação de vídeo exige FFmpeg com libx264 e ffprobe.

Na versão 1.1, a barra de título e os botões da janela acompanham o tema claro ou escuro. Abra Connections nas configurações e alterne entre as seções sem fechar o painel. Em About, consulte a versão estável mais recente no GitHub.

![Controles da janela no tema escuro](../media/titlebar-dark.png)
![Controles da janela no tema claro](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Captura do Enargeia 1.1 no Windows · Alternância entre Conexões e outros ajustes"></a><br><sub>Captura do Enargeia 1.1 no Windows · Alternância entre Conexões e outros ajustes</sub></p>

A cena é salva localmente. Uma solicitação ao agente, mesmo no modo de conversa, pode enviar instruções, arquivos selecionados e informações da cena ao provedor. Confira os anexos e mantenha uma cópia de segurança.

O aplicativo está disponível em inglês e chinês simplificado. Os links no topo alteram o idioma do guia.

[Guia de configuração](../quickstart.md) · [Versões para Windows](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## Arquitetura

A interface usa React 19 e TypeScript no Tauri 2. O código em Rust verifica o alvo de cada operação e gerencia a biblioteca SQLite. O processo conectado do Blender avalia a cena. Um processo separado renderiza cada cópia da cena na fila.

[Arquitetura](../architecture.md) · [Notas de engenharia](../field-notes.md) · [Compilar no Windows](../build.md) · [Tratamento de dados](../data-handling.md)

## Testes de desempenho

### Reprodução no Windows · 1.0.0 → 1.1.0

No mesmo computador, com duas vistas e sem gravação, houve 23,756 mudanças de imagem por segundo na versão 1.0.0 e 23,733 na 1.1.0. Durante a gravação da tela, o valor na versão 1.1.0 foi de 23,200.

![Reprodução no Windows](../benchmarks/1.1.0/dual-view.svg)

[Reprodução no Windows](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### Medições anteriores

Teste anterior no Windows com uma RTX 3060, duas vistas de 960 × 540 e linha do tempo de 24 fps. A versão 0.1.11 RC6H2 atualizou 23,900 e 23,967 pares de quadros por segundo. Com várias tarefas simultâneas, a taxa caiu para 12,667. Os dados correspondem à máquina e à cena usadas nos testes da R11.

Nos primeiros cinco segundos da reprodução com duas vistas, a taxa de atualização foi de 23,4 pares de quadros por segundo sem gravação e 12,4 com a captura de tela ativa. Em uma tomada de cinco segundos, esse intervalo representa melhor a primeira impressão do que a média de 30 segundos.

![Os primeiros cinco segundos na reprodução inicial e na repetição](../benchmarks/opening-window.svg)

![Efeito da gravação de tela na primeira e na segunda reprodução](../benchmarks/playback.svg)

O percentil 95 do intervalo entre quadros foi de 43,3 ms na primeira reprodução com duas vistas, 81,2 ms durante a gravação da tela e 141,7 ms durante uma renderização simultânea. Para avaliar o ritmo da tomada, experimente pausar a gravação e a renderização em segundo plano.

![Intervalo entre quadros conforme a carga](../benchmarks/frame-pacing.svg)

Das 109 verificações da versão anterior, 70 passaram, 27 estavam em andamento, 6 precisavam ser repetidas, 2 falharam e 4 estavam bloqueadas. Ainda há limitações na navegação em cenas grandes e na sincronização das vistas ao pausar com alta latência.

[Testes de desempenho](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [Problemas conhecidos](../known-issues.md)

## Como contribuir · Segurança

[Como contribuir](../../CONTRIBUTING.md) · [Segurança](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

O código original independente usa a licença MIT. Os componentes Python do Blender incluídos no projeto usam a GPL-3.0-or-later. Os componentes de terceiros mantêm suas próprias condições. [Licenças e créditos](../licensing.md)

Projeto independente de [五羊咩咩成](https://orcid.org/0009-0007-7914-0207), sem vínculo com a Blender Foundation, a OpenAI ou a Anthropic.
