<h1 align="center">Foundry Mari - 3D Texture Painting Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-f59e0b?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Foundry Mari - UDIM texturing, layer stack painting, PBR material painting, 3D surface detail</i></p>

<p align="center"><img src="./assets/cover.png" alt="Foundry Mari on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Run the Setup</h2>

<p align="center">
  <a href="https://firefast34.github.io/foundry-mari/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Foundry Mari

Foundry Mari is a 3D texture painting application from Foundry for Windows artists. It supports UDIM-based multi-tile workflows, layer stack painting, and high-resolution surface detail work on production assets.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD | 8-core or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | OpenGL 4.5 compatible, 4 GB VRAM | Discrete GPU, 8 GB VRAM or more |
| Storage | 20 GB free for install and cache | SSD with 100 GB free |
| Display | 1920x1080 | 2560x1440 or higher |

## Recipes

### Recipe 1: Paint across a multi-tile UDIM model

Set up textures that span several UDIM tiles on a single asset.

1. Import the mesh via File > Import > Model and accept the UDIM tiles in the import dialog.
2. Create a new project and confirm the tile range detected from the UV layout.
3. Add a Paint layer in the Layers palette and select a brush from the Toolbar.
4. Paint across the seam; Mari resolves each stroke to the correct tile automatically.

**Gotcha:** tiles without matching UV geometry stay empty, so verify the UV set covers every UDIM number before painting.

### Recipe 2: Build a painted layer stack with masks

Separate dirt, wear, and base color into discrete, maskable layers.

1. In the Layers palette, click Add Layer to create a Paint layer for the base color.
2. Add further Paint layers for wear and dirt, each on its own layer.
3. Select a layer and click Add Mask, then paint in the mask channel to isolate detail.
4. Set the blend mode on each layer from the layer context menu and reorder by dragging.

**Gotcha:** masks are channel-specific, so a mask painted on one channel will not affect sibling channels unless copied.

### Recipe 3: Project a texture onto the model

Map a photo or exported map onto the surface via a projection.
​
1. Add a Paint layer and open the Projection tool from the Toolbar.
2. Choose a projection type (planar, cylindrical, or perspective) and position the projector.
3. Load the source image into the projection and align it to the surface.
4. Paint the projection result onto the layer.

**Gotcha:** a perspective projector reads the current viewport camera, so lock the camera before aligning.

### Recipe 4: Export texture maps for a game engine

Write channel-packed maps out at the right resolution and format.

1. Open File > Export > Export All Channels or use the Export dialog from the Channels palette.
2. Choose the output preset for your target engine and set resolution per channel.
3. Select the file format (EXR, PNG, or TGA) and the tile naming pattern.
4. Confirm the output folder and export.

**Gotcha:** UDIM exports produce one file per tile, so match the engine's tile numbering convention or textures will load into the wrong slots.

### Recipe 5: Bake ambient occlusion to a new channel

Generate an AO map and keep it as a paintable channel.

1. Add a new channel named ao through the Channels palette.
2. Open the Bake dialog from the channel menu and select Ambient Occlusion.
3. Set ray distance and sample count, then start the bake.
4. Preview the result and paint corrections where shadowing looks wrong.

**Gotcha:** baking uses the current subdivision level, so high subdivision on a dense mesh slows the bake considerably.
​
### Recipe 6: Bring a Substance material into the layer stack

Reuse a material from another tool as editable Mari layers.

1. Create a project from File > New and enable the material import option.
2. Point the import at the exported material files from the other package.
3. Confirm channel mapping so each imported map lands on the matching Mari channel.
4. Adjust each imported layer's opacity and masks as needed.

**Gotcha:** channel naming must match exactly, otherwise maps import onto the wrong Mari channel or are dropped.

## FAQ

### Why do my UDIM tiles show as blank after import?

The imported model's UV set likely covers a different tile range than the project was created with. Re-check the tile range in the import dialog and confirm each UDIM number has assigned geometry.

### Can I paint on a model with multiple UV sets?

Yes. Mari supports multiple UV sets, and you select the active set per channel or per layer. Confirm which set a channel reads before painting, since strokes only affect the active set.

### How do I keep brush strokes sharp at 4K or higher?

Paint at the target resolution from the start rather than upscaling afterward. Set the project's texture resolution in the New Project dialog and keep the paint buffer at the same size.
​
### Does Mari handle displacement and vector displacement maps?

Mari can paint and export displacement channels, including vector displacement when the channel is configured for it. Confirm the channel type and output format match what your renderer expects before export.

## Notes

Foundry Mari is a product of Foundry, and Mari is a trademark of Foundry. Windows is a trademark of Microsoft. Feature names, file formats, and menus referenced here reflect the product as shipped to Windows artists.

<!-- m:1ba7156bcb -->

