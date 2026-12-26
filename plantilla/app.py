#!/usr/bin/env python3
"""Prepara el repositorio de una app de LibilOS a partir de su app.json.
Uso: app.py CARPETA. Se puede repetir: solo rehace lo que depende de app.json y nunca toca qml/ ni src/."""
import json, re, sys
from pathlib import Path
K = Path(__file__).resolve().parent.parent
R = Path(sys.argv[1]).resolve(); A = json.loads((R/'app.json').read_text()); N = R.name; P = 'libilos-' + N
js = (K/'qml/Libilos/datos.js').read_text()
def valor(tabla, k, defecto):
    t = js[js.index(tabla):]; m = re.search(r'"?%s"?\s*:\s*"([^"]+)"' % re.escape(k), t); return m.group(1) if m else defecto
COL = {'azul': ("#4C74DE", "#6D90EC", "#FFFFFF"), 'sol': ("#F5B82E", "#FFD978", "#12256B"), 'verde': ("#1F7A5C", "#145A43", "#FFFFFF"), 'cielo': ("#A9C6F5", "#D3E2FB", "#12256B"), 'loza': ("#FFFFFF", "#D3E2FB", "#12256B"), 'grana': ("#B8324F", "#D45872", "#FFFFFF")}
pz = A.get('pieza', A['nombre']); c = COL[A.get('color') or valor('COLOR_APP', pz, 'loza')]; d = A.get('trazo') or valor('ICONOS', pz, '')
def pon(p, t, modo=0o644, solo_si_falta=False):
    p = R/p
    if solo_si_falta and p.exists(): return
    p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t); p.chmod(modo)
pon(f'datos/{A["id"]}.svg', f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 62 62"><path fill="{c[0]}" d="M22 0h18a22 22 0 0 1 22 22v18a22 22 0 0 1-22 22H7a7 7 0 0 1-7-7V22A22 22 0 0 1 22 0z"/><path fill="{c[1]}" d="M28 0h12a22 22 0 0 1 22 22v12A34 34 0 0 1 28 0z"/><path transform="translate(15 15) scale(1.3333)" fill="none" stroke="{c[2]}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" d="{d}"/></svg>\n')
Q = A.get('binario') or f'libilos-app /usr/share/libilos/apps/{N}'  # las nativas no usan el lanzador QML
pon(f'datos/{A["id"]}.desktop', '[Desktop Entry]\nType=Application\n' + f'Name={A["nombre"]}\nComment={A["descripcion"]}\nExec={Q} %U\nIcon={A["id"]}\nTerminal=false\nStartupWMClass={A["id"]}\nCategories={A.get("categoria", "Utility;")}\nX-LibilOS-Trazo={d}\nX-LibilOS-Color={A.get("color") or valor("COLOR_APP", pz, "loza")}\n' + (f'MimeType={";".join(A["mime"])};\n' if A.get('mime') else '') + (f'X-LibilOS-Recibe={";".join(A["recibe"])};\n' if A.get('recibe') else '') + (f'X-LibilOS-Permisos={";".join(A["permisos"])};\n' if A.get('permisos') else '') + (f'Actions={";".join(a["k"] for a in A["atajos"])};\n' + ''.join(f'\n[Desktop Action {a["k"]}]\nName={a["n"]}\nExec={Q} {a["arg"]}\n' for a in A['atajos']) if A.get('atajos') else ''))
rust = (R/'Cargo.toml').exists() or 'nucleo' in A
if rust: pon('Cargo.toml', f'''[package]
name = "{P}"
version = "0.1.0"
edition = "2021"
rust-version = "1.85"
resolver = "3"
license = "GPL-3.0-or-later"

[[bin]]
name = "{P}-nucleo"
path = "src/main.rs"

[dependencies]
libilos-kit = {{ path = "../../libs/ui-kit/rust" }}

[profile.release]
lto = "thin"
strip = "debuginfo"
''', solo_si_falta=True)
bins = re.findall(r'\[\[bin\]\]\s*\nname = "([^"]+)"', (R/'Cargo.toml').read_text()) if rust else []
srv = sorted((R/'servicio').glob('*')) if (R/'servicio').is_dir() else []
pon('LICENSE', (K/'LICENSE').read_text()); pon('.gitignore', (K/'.gitignore').read_text())
pon('README.md', f'# {A["nombre"]}\n\n{A["descripcion"]}\n\n- `app.json`: datos de la app; `libs/ui-kit/plantilla/app.py` genera con ellos el empaquetado.\n- `qml/`: interfaz, con los componentes de `libs/ui-kit`.\n' + ('- `src/`: núcleo en Rust. Habla con la interfaz con una línea de JSON por mensaje.\n' if rust else '') + ('- `pruebas/`: recorrido automático con capturas (`build/image/ensayo.sh`).\n') + f'\nConstruir: `bash build/image/paquete.sh apps/{N}`. Licencia: GPL-3.0-or-later.\n', solo_si_falta=True)
pon('debian/source/format', '3.0 (native)\n')
pon('debian/changelog', f'{P} (0.1.0) trixie; urgency=medium\n\n  * Primera versión.\n\n -- LibilOS <libilos@localhost>  Sat, 26 Dec 2026 02:00:00 -0600\n', solo_si_falta=True)
dep = ', '.join((['${shlibs:Depends}'] if rust else []) + ['${misc:Depends}', 'libilos-kit (>= 0.1.0)'] + A.get('depende', []))
rec = ', '.join(A.get('recomienda', []))
pon('debian/control', f'Source: {P}\nSection: misc\nPriority: optional\nMaintainer: LibilOS <libilos@localhost>\nBuild-Depends: debhelper-compat (= 13)' + (', cargo, libsqlite3-dev, pkg-config' if rust else '') + ''.join(', ' + x for x in A.get('construye', [])) + f'\nStandards-Version: 4.7.2\nRules-Requires-Root: no\n\nPackage: {P}\nArchitecture: {"arm64" if rust else "all"}\nDepends: {dep}\n' + (f'Recommends: {rec}\n' if rec else '') + f'Description: {A["nombre"]} de LibilOS\n {A["descripcion"]}\n')
I = f'debian/{P}/usr'
r = ['#!/usr/bin/make -f', 'export CARGO_TARGET_DIR ?= $(CURDIR)/target', '%:', '\tdh $@', 'override_dh_auto_configure:', 'override_dh_auto_clean:']
r += ['override_dh_auto_build:'] + (['\tcargo build --release --locked'] if rust else []) + ['override_dh_auto_test:'] + (['\tcargo test --release --locked'] if rust else [])
r += ['override_dh_auto_install:', f'\tinstall -d {I}/share/libilos/apps/{N}', f'\tcp -r app.json {"" if A.get("binario") else "qml "}{I}/share/libilos/apps/{N}/', f'\tinstall -D -m644 datos/{A["id"]}.desktop {I}/share/applications/{A["id"]}.desktop', f'\tinstall -D -m644 datos/{A["id"]}.svg {I}/share/icons/hicolor/scalable/apps/{A["id"]}.svg']
r += [f'\tinstall -D -m755 -t {I}/lib/libilos $(CARGO_TARGET_DIR)/release/{b}' for b in bins]
r += [f'\tinstall -D -m644 servicio/{s.name} {I}/' + (f'lib/systemd/user/{s.name}' if s.suffix in ('.service', '.timer', '.path') and not s.name.startswith('org.') else f'share/dbus-1/services/{s.name}') for s in srv]
r += ['override_dh_strip:', '\tdh_strip --no-automatic-dbgsym', 'override_dh_installsystemduser:', '']
pon('debian/rules', '\n'.join(r), 0o755)
us = [s.name for s in srv if s.suffix in ('.service', '.timer', '.path') and not s.name.startswith('org.') and 'WantedBy' in s.read_text()]
if us: pon(f'debian/{P}.postinst', '#!/bin/sh\nset -e\nsystemctl --global enable ' + ' '.join(us) + ' >/dev/null 2>&1 || true\n#DEBHELPER#\n', 0o755)
print(P, 'listo')
