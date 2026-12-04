//! Vector Web's stand-ins for modules that still need the native platform: each keeps its
//! items and signatures, every function body becomes `unimplemented!`, so the rest of the
//! client compiles unchanged and a call that reaches one names what is left to port.

use std::path::{Path, PathBuf};

use syn::visit_mut::VisitMut;

/// Crates the browser build doesn't link.
const NATIVE_CRATES: &[&str] = &["cpal", "wry", "xcap", "openh264", "nokhwa", "rav1d", "dirs", "sysinfo", "arboard", "ffmpeg_next", "gtk", "webkit2gtk", "x11rb", "zbus", "objc2", "windows", "libwebp_sys"];

/// Paths the browser build doesn't have, by their leading segments.
const NATIVE_PATHS: &[&[&str]] = &[
    &["vector_media", "calls"],
    &["vector_media", "miniapps"],
    &["vector_media", "whisper"],
    &["vector_media", "net"],
    &["vector_media", "services"],
    &["vector_media", "audio"],
    &["vector_media", "audio_codecs"],
    &["vector_media", "image_cache"],
    &["vector_core", "media", "import"],
    &["vector_core", "vcache"],
    &["vector_core", "resume"],
    &["vector_translate", "hy"],
    &["tokio", "fs"],
    &["tokio", "net"],
    &["vector_core", "net", "Resp"],
    &["crate", "calls"],
];

struct Stub<'a> {
    /// The file being stubbed, which `include_bytes!` paths are relative to.
    dir: PathBuf,
    aliases: &'a [String],
}

fn native_path(segments: &[String]) -> bool {
    native_path_in(segments, &[])
}

fn native_path_in(segments: &[String], aliases: &[String]) -> bool {
    segments.first().is_some_and(|s| NATIVE_CRATES.contains(&s.as_str()) || aliases.contains(s))
        || NATIVE_PATHS.iter().any(|p| segments.len() >= p.len() && p.iter().zip(segments).all(|(a, b)| a == b))
}

fn stub_block() -> syn::Block {
    syn::parse_quote!({ unimplemented!("Vector Web") })
}

/// What a stand-in returns: nothing, an empty value or an error where its type has one, so
/// the browser build carries on past code it can't run yet.
fn soft_block(output: &syn::ReturnType) -> syn::Block {
    let syn::ReturnType::Type(_, t) = output else {
        return syn::parse_quote!({});
    };
    let syn::Type::Path(p) = &**t else {
        return match &**t {
            syn::Type::Tuple(t) if t.elems.is_empty() => syn::parse_quote!({}),
            syn::Type::Tuple(t) if t.elems.iter().all(defaultable) => syn::parse_quote!({ Default::default() }),
            _ => stub_block(),
        };
    };
    let Some(last) = p.path.segments.last() else { return stub_block() };
    match last.ident.to_string().as_str() {
        "Result" if quote::ToTokens::to_token_stream(&last.arguments).to_string().replace(' ', "").ends_with(",String>") => {
            syn::parse_quote!({ Err(String::from("not available on Vector Web yet")) })
        }
        "Option" => syn::parse_quote!({ None }),
        "Vec" | "String" | "bool" | "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" | "f32" | "f64"
        | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "VecDeque" | "SharedString" | "Value" => syn::parse_quote!({ Default::default() }),
        _ => stub_block(),
    }
}

/// A type whose `Default` is a plain empty value: std scalars, containers and tuples of them.
fn defaultable(t: &syn::Type) -> bool {
    match t {
        syn::Type::Tuple(t) => t.elems.iter().all(defaultable),
        syn::Type::Path(p) => p.path.segments.last().is_some_and(|l| {
            matches!(
                l.ident.to_string().as_str(),
                "Option" | "Vec" | "String" | "bool" | "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64"
                    | "isize" | "f32" | "f64" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" | "VecDeque" | "SharedString" | "Value"
            )
        }),
        _ => false,
    }
}

impl Stub<'_> {
    /// The stand-in body, or `None` to keep a pure `-> impl Trait` helper's own.
    fn body_for(&self, sig: &syn::Signature, body: &syn::Block) -> Option<syn::Block> {
        let text = quote::ToTokens::to_token_stream(body).to_string();
        let native = NATIVE_CRATES.iter().map(|c| c.to_string()).chain(self.aliases.iter().cloned()).any(|c| text.contains(&format!("{c} ::")));
        // Defaults build plain values: keep them, so a stand-in type still constructs.
        if sig.ident == "default" && !native {
            return None;
        }
        if !returns_impl(sig) {
            return Some(soft_block(&sig.output));
        }
        if quote::ToTokens::to_token_stream(&sig.output).to_string().contains("IntoElement") {
            return Some(syn::parse_quote!({ gpui::Empty }));
        }
        let sig_text = quote::ToTokens::to_token_stream(&sig.inputs).to_string();
        if !native && !sig_text.contains("()") {
            return None;
        }
        let out = quote::ToTokens::to_token_stream(&sig.output).to_string();
        if out.contains("IntoElement") {
            return Some(syn::parse_quote!({ gpui::Empty }));
        }
        if let Some(n) = fn_arity(&sig.output) {
            let args = (0..n).map(|_| quote::quote!(_));
            return Some(syn::parse_quote!({ move |#(#args),*| unimplemented!("Vector Web") }));
        }
        Some(if out.contains("Iterator") {
            syn::parse_quote!({ std::iter::empty() })
        } else if out.contains("IntoElement") {
            syn::parse_quote!({ gpui::Empty })
        } else {
            stub_block()
        })
    }
}

impl VisitMut for Stub<'_> {
    fn visit_expr_path_mut(&mut self, e: &mut syn::ExprPath) {
        let segments: Vec<String> = e.path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segments.len() == 2 && segments[0] == "libc" && segments[1].starts_with('E') {
            *e = syn::parse_quote!(i32::MAX);
        }
    }
    fn visit_type_mut(&mut self, t: &mut syn::Type) {
        if let syn::Type::Path(p) = t {
            let segments: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
            if p.qself.is_none() && native_path_in(&segments, self.aliases) {
                *t = syn::parse_quote!(());
                return;
            }
        }
        syn::visit_mut::visit_type_mut(self, t);
    }
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        if m.path.is_ident("include_bytes") || m.path.is_ident("include_str") {
            if let Ok(lit) = syn::parse2::<syn::LitStr>(m.tokens.clone()) {
                let abs = self.dir.join(lit.value());
                let abs = abs.to_string_lossy();
                m.tokens = quote_lit(&abs);
            }
        }
    }
    fn visit_item_fn_mut(&mut self, f: &mut syn::ItemFn) {
        self.visit_signature_mut(&mut f.sig);
        if let Some(b) = self.body_for(&f.sig, &f.block) {
            *f.block = b;
        }
    }
    fn visit_impl_item_fn_mut(&mut self, f: &mut syn::ImplItemFn) {
        self.visit_signature_mut(&mut f.sig);
        if let Some(b) = self.body_for(&f.sig, &f.block) {
            f.block = b;
        }
    }
    fn visit_trait_item_fn_mut(&mut self, f: &mut syn::TraitItemFn) {
        self.visit_signature_mut(&mut f.sig);
        if f.default.is_some() {
            f.default = Some(stub_block());
        }
    }
}

/// How many arguments a `-> impl Fn(..)` return takes.
fn fn_arity(output: &syn::ReturnType) -> Option<usize> {
    let syn::ReturnType::Type(_, t) = output else { return None };
    let syn::Type::ImplTrait(i) = &**t else { return None };
    i.bounds.iter().find_map(|b| match b {
        syn::TypeParamBound::Trait(t) => t.path.segments.last().and_then(|s| match &s.arguments {
            syn::PathArguments::Parenthesized(p) if s.ident.to_string().starts_with("Fn") => Some(p.inputs.len()),
            _ => None,
        }),
        _ => None,
    })
}

/// `-> impl Trait` needs a concrete body to name its type: such helpers keep theirs.
fn returns_impl(sig: &syn::Signature) -> bool {
    matches!(&sig.output, syn::ReturnType::Type(_, t) if quote::ToTokens::to_token_stream(t).to_string().contains("impl "))
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("cfg") && a.meta.require_list().is_ok_and(|l| l.tokens.to_string() == "test"))
}

fn quote_lit(s: &str) -> proc_macro2::TokenStream {
    let lit = syn::LitStr::new(s, proc_macro2::Span::call_site());
    syn::parse_quote!(#lit)
}

/// The names a `use` brings in, each with the path it reaches by.
fn use_leaves(tree: &syn::UseTree, prefix: &mut Vec<String>, out: &mut Vec<(Vec<String>, Option<syn::Ident>)>) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            use_leaves(&p.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let mut path = prefix.clone();
            path.push(n.ident.to_string());
            out.push((path, (n.ident != "self").then(|| n.ident.clone()).or_else(|| prefix.last().map(|l| syn::Ident::new(l, n.ident.span())))));
        }
        syn::UseTree::Rename(r) => {
            let mut path = prefix.clone();
            path.push(r.ident.to_string());
            out.push((path, Some(r.rename.clone())));
        }
        syn::UseTree::Glob(_) => out.push((prefix.clone(), None)),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| use_leaves(t, prefix, out)),
    }
}

/// `u` without what the browser build lacks, and placeholder types for the names it dropped.
fn split_use(u: &syn::ItemUse, aliases: &mut Vec<String>) -> Option<Vec<syn::Item>> {
    let mut leaves = Vec::new();
    use_leaves(&u.tree, &mut Vec::new(), &mut leaves);
    if !leaves.iter().any(|(p, _)| native_path_in(p, aliases)) {
        return None;
    }
    let vis = &u.vis;
    let mut items = Vec::new();
    for (path, name) in leaves {
        if native_path_in(&path, aliases) {
            if let Some(name) = name {
                let first = name.to_string().chars().next().unwrap_or('a');
                if first.is_ascii_uppercase() {
                    items.push(syn::parse_quote!(#vis type #name = ();));
                } else {
                    aliases.push(name.to_string());
                }
            }
        } else if let Some(name) = name {
            let segs: Vec<syn::Ident> = path.iter().map(|s| syn::Ident::new(s, proc_macro2::Span::call_site())).collect();
            let last = segs.last().unwrap();
            if *last == name || last == "self" {
                let segs = if last == "self" { &segs[..segs.len() - 1] } else { &segs[..] };
                items.push(syn::parse_quote!(#vis use #(#segs)::*;));
            } else {
                items.push(syn::parse_quote!(#vis use #(#segs)::* as #name;));
            }
        }
    }
    Some(items)
}

fn path_attr(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find(|a| a.path().is_ident("path")).and_then(|a| match &a.meta {
        syn::Meta::NameValue(nv) => match &nv.value {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    })
}

/// A trait the stub replaced with a placeholder type.
fn dropped_type(items: &[syn::Item], segments: &[String]) -> bool {
    segments.len() == 1
        && items.iter().any(|i| matches!(i, syn::Item::Type(t) if t.ident == segments[0] && matches!(&*t.ty, syn::Type::Tuple(t) if t.elems.is_empty())))
}

/// `file` stubbed, its out-of-line child modules inlined from `dir`.
fn stub_items(file: &Path, dir: &Path, deps: &mut Vec<PathBuf>) -> Vec<syn::Item> {
    deps.push(file.to_path_buf());
    let src = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let mut ast = syn::parse_file(&src).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let mut out = Vec::new();
    let mut aliases = Vec::new();
    for mut item in ast.items.drain(..) {
        if let syn::Item::Impl(i) = &item {
            if let Some((_, trait_path, _)) = &i.trait_ {
                let segments: Vec<String> = trait_path.segments.iter().map(|s| s.ident.to_string()).collect();
                if native_path_in(&segments, &aliases) || dropped_type(&out, &segments) {
                    continue;
                }
            }
        }
        if let syn::Item::Use(u) = &item {
            if let Some(items) = split_use(u, &mut aliases) {
                out.extend(items);
                continue;
            }
        }
        match &mut item {
            syn::Item::Mod(m) if is_test(&m.attrs) => continue,
            syn::Item::Fn(f) if is_test(&f.attrs) => continue,
            syn::Item::Mod(m) if m.content.is_none() => {
                let name = m.ident.to_string();
                let child = match path_attr(&m.attrs) {
                    Some(p) => file.parent().unwrap().join(p),
                    None if dir.join(format!("{name}.rs")).exists() => dir.join(format!("{name}.rs")),
                    None => dir.join(&name).join("mod.rs"),
                };
                let child_dir = if child.file_name().is_some_and(|f| f == "mod.rs") || path_attr(&m.attrs).is_some() {
                    child.parent().unwrap().to_path_buf()
                } else {
                    dir.join(&name)
                };
                let items = stub_items(&child, &child_dir, deps);
                m.attrs.retain(|a| !a.path().is_ident("path"));
                m.content = Some((Default::default(), items));
                m.semi = None;
            }
            _ => {}
        }
        Stub { dir: file.parent().unwrap().to_path_buf(), aliases: &aliases }.visit_item_mut(&mut item);
        out.push(item);
    }
    out
}

/// Writes `$OUT_DIR/webstub/<name>.rs` for each module path under `src/`.
pub fn generate(modules: &[&str]) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("webstub");
    std::fs::create_dir_all(&out).unwrap();
    for entry in modules {
        // `name=path` stubs a file the client includes by path, relative to `src/`.
        let (module, file) = match entry.split_once('=') {
            Some((name, path)) => (name, src.join(path)),
            None if src.join(format!("{entry}.rs")).exists() => (*entry, src.join(format!("{entry}.rs"))),
            None => (*entry, src.join(entry).join("mod.rs")),
        };
        let dir = if file.ends_with("mod.rs") { file.parent().unwrap().to_path_buf() } else { file.with_extension("") };
        let mut deps = Vec::new();
        let items = stub_items(&file, &dir, &mut deps);
        for d in deps {
            println!("cargo:rerun-if-changed={}", d.display());
        }
        let text = prettyplease::unparse(&syn::File { shebang: None, attrs: Vec::new(), items });
        std::fs::write(out.join(format!("{}.rs", module.replace('/', "__"))), text).unwrap();
    }
}
