//! Typesets each line of stdin (`D|source` or `I|source`) and prints one JSON line per formula,
//! for `tools/compare.py` to draw beside KaTeX.
use std::io::BufRead;
use vector_maths::{Op, typeset};

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("stdin");
        let Some((mode, src)) = line.split_once('|') else { continue };
        let Some(f) = typeset(src, mode == "D") else {
            println!("null");
            continue;
        };
        let pieces: Vec<String> = f
            .pieces
            .iter()
            .map(|p| {
                let ops: Vec<String> = p
                    .ops
                    .iter()
                    .map(|op| match *op {
                        Op::Glyph { id, x, y, scale, color } => format!("[\"g\",{id},{x},{y},{scale},{}]", color.map_or(-1, i64::from)),
                        Op::Rect { x, y, w, h, color } => format!("[\"r\",{x},{y},{w},{h},{}]", color.map_or(-1, i64::from)),
                        Op::Line { x0, y0, x1, y1, thick, color } => format!("[\"l\",{x0},{y0},{x1},{y1},{thick},{}]", color.map_or(-1, i64::from)),
                    })
                    .collect();
                format!("{{\"w\":{},\"a\":{},\"d\":{},\"s\":{},\"ops\":[{}]}}", p.width, p.ascent, p.descent, p.space, ops.join(","))
            })
            .collect();
        println!("[{}]", pieces.join(","));
    }
}
