# Kit de apps de LibilOS

- `nativo/`: `libilos-app`, el programa que abre la interfaz de una app (`qml/Main.qml`) y arranca su núcleo.
- `qml/Libilos/`: componentes con el tema Mosaico. Toda app los usa con `import Libilos`.
- `rust/`: `libilos-kit`, biblioteca de los núcleos: mensajes, base de datos, agenda, alarmas, avisos y D-Bus.
- `plantilla/app.py`: genera el empaquetado de una app a partir de su `app.json`.

## Reglas
- Ningún color, tamaño de letra ni duración fuera de `Tema`; texto mínimo de 14 y zonas táctiles de 48.
- El tema, el texto grande y el contraste alto cambian con la app abierta.
- La interfaz no toca archivos ni red: pide todo a su núcleo con `nucleo.orden({ o: … })`.

Licencia: GPL-3.0-or-later. Gabarito: OFL.
