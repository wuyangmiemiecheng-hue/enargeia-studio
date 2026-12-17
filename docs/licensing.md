# Licensing and credits

[Back to Enargeia](../README.md) · [MIT text](../LICENSE) · [GNU GPL text](../LICENSES/GPL-3.0-or-later.txt)

| Scope | Terms |
|---|---|
| Original standalone desktop application code, independent tooling and original documentation | [MIT](../LICENSE), copyright © 2026 五羊咩咩成, except where a component carries its own terms. |
| Blender-side Python integration, including `packages/blender-addon`, `packages/render/worker.py` and scripts that use the Blender Python API | Distributed under [GPL-3.0-or-later](../LICENSES/GPL-3.0-or-later.txt). Keep the corresponding source and license with distributed copies. Check individual file headers and upstream notices. |
| Liquid Glass | [Upstream project](https://github.com/bilalgursen/liquid-glass) by Bilal Abdullah Gürşen. [Original MIT notice](../LICENSES/Liquid-Glass.txt) retained. |
| Dependency code, generated assets and packaging components | The applicable upstream terms remain in force. See the [inventory and notices](THIRD-PARTY.md). |
| Media, sample scenes, artwork and marks | The Enargeia name and logo, sample .blend files and demonstration media are outside the MIT code license. Check [media provenance](media/README.md) and third-party terms before reuse. |

Blender, local agent clients, [MCP for Blender](https://github.com/ahujasid/mcp-for-blender) and FFmpeg are installed separately. They retain their respective licenses and terms. A working local integration does not confer the right to redistribute those tools or credentials.

Enargeia is an independent community project. Blender is a trademark of the Blender Foundation. No sponsorship, endorsement or affiliation with the Blender Foundation, OpenAI or Anthropic is implied.

See the [Blender manual on the GPL](https://docs.blender.org/manual/en/latest/getting_started/about/license.html), [Blender licensing FAQ](https://www.blender.org/support/faq/), [Blender trademark policy](https://www.blender.org/about/trademark-policy/) and [MIT license reference](https://opensource.org/license/mit). Direct licensing questions to the project maintainer through a public issue without attaching private materials.

## Embedded Blender code

The embedded Python snippets that call the Blender API in the native renderer, its integration tests, and the MCP transport are also covered by GPL-3.0-or-later. This includes the snippets in `apps/desktop/src-tauri/src/render/r10.rs`, `apps/desktop/src-tauri/src/tests.rs`, `packages/agents/src/mcp.rs`, `packages/agents/src/transport.py` and `packages/agents/tests/t13.py`. The independent host code in those files is MIT licensed. The installer includes the editable Python bridge and worker. The Git tag and matching source archive contain the build files and source for the complete release.
