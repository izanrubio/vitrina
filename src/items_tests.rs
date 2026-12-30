use super::*;
use crate::store::ImageInfo;

pub fn item(text: Option<&str>) -> Item {
    Item {
        id: text.unwrap_or("image").into(),
        text: text.map(Into::into),
        image: text.is_none().then_some(ImageInfo { width: 1, height: 1 }),
        pinned: false,
        at: 0,
        pasted_in: Vec::new(),
    }
}

fn all_are(kind: Kind, samples: &[&str]) {
    let wrong: Vec<_> = samples
        .iter()
        .map(|text| (text, kind_of(&item(Some(text)))))
        .filter(|(_, found)| *found != kind)
        .collect();
    assert!(wrong.is_empty(), "not {kind:?}: {wrong:#?}");
}

#[test]
fn code_is_recognized() {
    all_are(
        Kind::Code,
        &[
            "const saludo = (nombre) => {\n  return `Hola, ${nombre}`;\n};",
            "console.log(\"hola\");",
            "import { useState } from 'react';",
            "def suma(a, b):\n    return a + b",
            "for i in range(10):\n    print(i)",
            "print(\"hola\")",
            "<div class=\"card\">\n  <h1>Hola</h1>\n</div>",
            "<img src=\"foto.png\">",
            ".card {\n  color: red;\n  padding: 8px;\n}",
            "SELECT nombre, total FROM pedidos WHERE total > 100;",
            "select * from users",
            "INSERT INTO users (name) VALUES ('Ana');",
            "{\"nombre\": \"Ana\", \"edad\": 30}",
            "[\n  { \"id\": 1 },\n  { \"id\": 2 }\n]",
            "npm install react",
            "git commit -m \"arreglo\"",
            "git push origin main",
            "docker compose up -d",
            "sudo apt update && sudo apt upgrade",
            "$env:Path = 'C:\\bin'",
            "Get-ChildItem -Recurse | Select-Object Name",
            "php artisan migrate",
            "<?php\necho $user->name;",
            "$user = User::find(1);",
            "Route::get('/', [HomeController::class, 'index']);",
            "fn main() {\n    println!(\"hola\");\n}",
            "#include <stdio.h>\nint main() { return 0; }",
            "public class Main {\n  public static void main(String[] args) {}\n}",
            "name: CI\non:\n  push:\n    branches: [main]",
            "#!/bin/bash\necho hola",
            "useEffect(() => {}, []);",
            "array.map(x => x * 2)",
            "if (a === b) return;",
            "x = 5\ny = x + 1",
            "API_KEY=abc123\nDEBUG=true",
            "import os",
            "cd ~/proyectos",
            "curl -X POST https://api.ejemplo.com",
            "@media (max-width: 600px) {\n  nav { display: none; }\n}",
            "$ npm run dev",
            "Write-Host 'hola'",
        ],
    );
}

#[test]
fn link_is_recognized() {
    all_are(
        Kind::Link,
        &[
            "https://github.com/izanrubio/vitrina",
            "http://localhost:3000/login?next=%2F",
            "www.google.com",
            "github.com/izanrubio",
            "https://es.wikipedia.org/wiki/Portapapeles_(inform%C3%A1tica)",
            "https://a.com\nhttps://b.com/x",
            "mailto:hola@ejemplo.com",
        ],
    );
}

#[test]
fn color_is_recognized() {
    all_are(
        Kind::Color,
        &[
            "#7C5CFF",
            "#fff",
            "#7c5cff80",
            "rgb(124, 92, 255)",
            "rgba(0, 0, 0, 0.5)",
            "rgb(124 92 255 / 50%)",
            "hsl(252, 100%, 68%)",
            "hsl(252deg 100% 68%)",
            "oklch(0.65 0.2 290)",
        ],
    );
}

#[test]
fn text_is_recognized() {
    all_are(
        Kind::Text,
        &[
            "Hola, ¿quedamos mañana?",
            "Nos vemos a las 8; trae pan.",
            "Calle Mayor 12, 3.º B, 28013 Madrid",
            "hola@ejemplo.com",
            "+34 600 123 456",
            "ES91 2100 0418 4502 0005 1332",
            "12345",
            "#vacaciones",
            "Mira esto: https://github.com",
            "Lista:\n- pan\n- leche\n- huevos",
            "Te quiero <3",
            "A -> B -> C",
            "2 + 2 = 4",
            "Precio: 10 €; envío gratis;",
            "If you want, return it for a refund (within 30 days).",
            "Import the photos from your phone; then delete them.",
            "Select a color from the list",
            "Let me know = pronto",
            "informe.pdf",
            "Terminado.Mañana seguimos",
            "Hola (Ana) :)",
            "Asunto: Reunión\nHora: 10:30\nLugar: oficina",
            "git es una herramienta muy útil para trabajar en equipo.",
            "For example:",
            "If you have questions: call me",
            "Ana <ana@ejemplo.com>",
            "Start-up de Madrid",
            "persona(s)",
            "go to the store and make a cake",
            "sudoku fácil",
            "Compra:\nPan: 2\nLeche: 1",
            "[pendiente] llamar a Ana",
            "{nombre}",
            "Total = 25 €",
            "notas.md",
            "¡Hola! (te llamo luego); un beso",
            "https://a.com y https://b.com",
            "C:\\Users\\Ana\\Documents\\informe.docx",
        ],
    );
}

#[test]
fn images_and_things_that_look_like_colors() {
    assert_eq!(kind_of(&item(None)), Kind::Image);
    assert_eq!(kind_of(&item(Some("#hola"))), Kind::Text);
    assert_eq!(kind_of(&item(Some("rgb(12, 34, 56)"))), Kind::Color);
}

#[test]
fn search_ignores_accents_and_word_order_and_pinned_items_have_their_filter() {
    let mut items = ["Reunión del lunes", "Compra", "lunes: reunion"]
        .map(|text| (item(Some(text)), Kind::Text));
    items[2].0.pinned = true;
    assert_eq!(filter(&items, "lunes reunion", Filter::All), [0, 2]);
    assert_eq!(filter(&items, "", Filter::Pinned), [2]);
    assert!(filter(&items, "", Filter::Kind(Kind::Image)).is_empty());
}
