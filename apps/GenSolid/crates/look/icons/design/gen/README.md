# Original GEN interface glyphs

`required-glyphs.txt` records separately authored neutral construction outlines and tool-result
strokes. The inputs are original 32-unit vector diagrams, not traces, recolours, templates,
or derivatives of the removed art. The generator expands them onto the renderer's 64-unit grid
and maps the strokes to existing theme roles. The theme can recolor them normally.

Run `python3 crates/look/icons/design/gen/generate.py` from the application root to regenerate;
add `--check` to validate byte equality, required alias/accent coverage, and distinct designs.
The 60 pre-existing permissively licensed masters are not overwritten. Original upstream
notices and attribution are preserved as records of the original distribution.

`workbench-glyphs.txt` adds 46 common file and workbench controls (including native link
indicators, not copies of service logos).

The generated `placeholder` is used only by the upstream renderer for unresolved UI names.
It is not substituted for any required operation icon. This covers the 124 masters required by
alias/accent metadata and the renderer fallback, not all icons the entire application may
request or visual parity with the original released artwork.
