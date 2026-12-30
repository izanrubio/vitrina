<div align="center">
  <img src="docs/icon.svg" width="96" alt="">
  <h1>Vitrina</h1>
  <p><b>Todo lo que copias, a la vista.</b><br>Un historial del portapapeles rápido y bonito para Windows.</p>
  <p><a href="README.md">English</a></p>
</div>

Pulsa <kbd>Alt</kbd>+<kbd>V</kbd>, busca lo que copiaste y dale a <kbd>Intro</kbd>: se pega donde estabas escribiendo.

![Vitrina sugiere código en el editor y enlaces en el navegador, busca y cambia de aspecto](docs/demo.es.gif)

## Qué hace

- **Se adapta a donde vas a pegar.** En el editor te sugiere código; en el navegador, enlaces; y aprende de lo que pegas en cada app. Lo último que copiaste siempre va primero.
- **Lo ves antes de pegarlo.** Vista previa de imágenes, colores, código, enlaces y texto.
- **Lo encuentras rápido.** Busca mientras escribes, sin importar los acentos, o filtra por tipo.
- **Guarda lo importante.** Lo que fijas tiene su propio filtro y nunca se borra solo.
- **Es privado.** Tu historial se guarda cifrado en tu equipo. Sin cuenta, sin conexión y sin telemetría. No guarda lo que las apps marcan como confidencial, como hacen la mayoría de gestores de contraseñas, y puedes elegir apps de las que nunca guarde nada.
- **A tu gusto.** Tema, brillo, tamaño, idioma, atajo, dónde se abre, pegar con un clic, cuánto guarda y durante cuánto tiempo.
- **En español e inglés**, claro y oscuro, según tu Windows o como tú elijas.

## Atajos

| Teclas | Acción |
| --- | --- |
| <kbd>Alt</kbd>+<kbd>V</kbd> | Abrir o cerrar (se cambia en Ajustes) |
| <kbd>↑</kbd> <kbd>↓</kbd> | Moverse por el historial |
| <kbd>Intro</kbd> | Pegar el elemento seleccionado |
| <kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Pegar uno de los nueve primeros |
| <kbd>Tab</kbd> | Siguiente filtro |
| <kbd>Ctrl</kbd>+<kbd>P</kbd> | Fijar o desfijar |
| <kbd>Ctrl</kbd>+<kbd>Supr</kbd> | Eliminar |
| <kbd>Esc</kbd> | Cerrar |

Vitrina arranca con Windows y espera en la bandeja. Con clic derecho en su icono puedes cambiar eso, pausar la captura o vaciar el historial.

## Conviene saber

- Se guardan los últimos 500 elementos (se cambia en Ajustes), más todos los fijados, en `%LOCALAPPDATA%\io.github.izanrubio.vitrina`.
- Windows cifra los archivos para tu cuenta de usuario. No los pueden leer otras cuentas ni quien los copie; un programa que ejecutes tú sí podría.
- El texto se pega sin formato. Los archivos copiados y los textos de más de 1 MB todavía no se guardan.
- Windows no deja que Vitrina escriba en apps abiertas como administrador. El elemento queda copiado: pulsa <kbd>Ctrl</kbd>+<kbd>V</kbd>.

## Compilarlo

Necesitas [Rust](https://rustup.rs) y las herramientas de C++ de Visual Studio. La interfaz se dibuja con [Rune](https://github.com/anomalyco/rune).

```sh
cargo test
VITRINA_TEST=1 cargo run         # una copia con su propio historial, junto a la de verdad
cargo run --features demo -- --demo   # datos de ejemplo
cargo build --release && makensis -DVERSION=0.5.0 installer.nsi   # el instalador, con NSIS
```

La primera compilación tarda varios minutos.

## Licencia

[MIT](LICENSE)
