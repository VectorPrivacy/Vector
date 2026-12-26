"""Speech and pictures of text for the language checks."""
import os, subprocess
from PIL import Image, ImageDraw, ImageFont

os.makedirs("ai", exist_ok=True)
SAY = {"en": "Hello, are you coming to dinner tonight? The new restaurant opens at seven, and I booked a table for four people.",
       "es": "Hola, buenos días. Mañana tengo que trabajar temprano, pero nos vemos el sábado en el parque."}
for lang, text in SAY.items():
    subprocess.run(["espeak-ng", "-v", lang, "-s", "145", "-w", f"ai/{lang}.wav", text], check=True)

def page(name, size, px, lines):
    img = Image.new("RGB", size, "white")
    d = ImageDraw.Draw(img)
    font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", px)
    for i, l in enumerate(lines):
        d.text((px, px + i * px * 2), l, "black", font=font)
    img.save(f"ai/{name}.png")

page("text", (900, 500), 32, ["Dinner is at seven tonight", "Bring 4 chairs and some water", "Call me: 555 0199"])
page("wide", (3000, 2000), 90, ["Train to London leaves 10:45", "Platform 6, coach B, seat 21", "Total paid 38.50", "Thank you for travelling"])
