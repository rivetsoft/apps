//! The derives behind `rivet-app`, used through it: `#[derive(rivet_app::Settings)]` and
//! `#[derive(rivet_app::Keyed)]`. What they write is in rivet-app's `settings` module.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Expr, ExprLit, Fields, Lit, LitStr, Path, Token, parse_macro_input};

/// A settings struct read from and written to `~/.config/PROGRAM/settings`, one attribute per
/// field:
///
/// - `#[key("name")]`, `#[key("name", default = EXPR)]`: a value (`rivet_app::settings::Value`),
///   its default when the file doesn't have it or it doesn't parse; add `range = A..=B` to keep it
///   within, `sync` to list it in `Self::SYNCED`, and `with = path` to read and write it
///   through `path::read` and `path::write`;
/// - `#[look]`, `#[look(accent = [R, G, B])]`: the look, with the app's own first accent, or
///   `#[look(with = path)]` to read it through `path`, for an app whose older files mean more;
/// - `#[menubar]`: the in-window menu bar's switch, defaulting as `rivet_menu::bar` says;
/// - `#[section]` (or `#[ai]`): a part that reads and writes its own keys
///   (`rivet_app::settings::Section`), such as the AI Tools switches;
/// - `#[keys(ALL)]`: the person's keys, a `Keymap` for the actions in `ALL`; `#[keys(ALL, ctrl_needs_shift)]`
///   keeps Ctrl and a letter for the program inside, as Terminal does;
/// - `#[file]`: the file as it was read, so lines this version doesn't know are written back;
/// - anything else is its `Default`, never read or written.
///
/// It writes `Self::PROGRAM`, `Self::SYNCED`, `load`, `from_file`, `store`, `save`, `file`
/// and `Default`, from `#[settings(program = "rivet-name")]` on the struct; add `words` to say a
/// failed save in the app's own words (`error-settings` in its catalog), `reload` to read the file
/// again before saving, so what another program wrote in it meanwhile is kept,
/// `path = FUNCTION` for a file kept somewhere of its own, and `hold = FLAG` for an
/// `AtomicBool` that stops saving while it's set.
#[proc_macro_derive(Settings, attributes(settings, key, section, look, ai, menubar, keys, file))]
pub fn derive_settings(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    settings(input).unwrap_or_else(syn::Error::into_compile_error).into()
}

/// A unit-only enum kept in a settings file by name: `ALL`, `name` and `parse`, and the
/// `rivet_app::settings::Keyed` trait, so a field of it needs only `#[key("…")]`. Each variant
/// is written as its name in snake case, or `#[key("name")]` on the variant.
#[proc_macro_derive(Keyed, attributes(key))]
pub fn derive_keyed(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    keyed(input).unwrap_or_else(syn::Error::into_compile_error).into()
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn keyed(input: DeriveInput) -> syn::Result<Tokens> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(&input.ident, "Keyed is for enums whose variants have no fields"));
    };
    let ty = &input.ident;
    let mut variants = Vec::new();
    let mut names = Vec::new();
    for v in &data.variants {
        if !matches!(v.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(v, "Keyed is for enums whose variants have no fields"));
        }
        let mut name = snake(&v.ident.to_string());
        for a in &v.attrs {
            if a.path().is_ident("key") {
                name = a.parse_args::<LitStr>()?.value();
            }
        }
        if names.contains(&name) {
            return Err(syn::Error::new_spanned(v, format!("two variants are both written \"{name}\"")));
        }
        variants.push(v.ident.clone());
        names.push(name);
    }
    let n = variants.len();
    let (imp, tyg, wher) = input.generics.split_for_impl();
    Ok(quote! {
        impl #imp #ty #tyg #wher {
            /// Every value, in the order they're declared.
            pub const ALL: [#ty; #n] = [#(#ty::#variants),*];

            /// The word it's written as in a settings file, which never changes once shipped.
            pub fn name(self) -> &'static str {
                match self {
                    #(#ty::#variants => #names,)*
                }
            }

            /// The value written as `word`, if there is one.
            pub fn parse(word: &str) -> ::core::option::Option<#ty> {
                match word {
                    #(#names => ::core::option::Option::Some(#ty::#variants),)*
                    _ => ::core::option::Option::None,
                }
            }
        }

        impl #imp ::rivet_app::settings::Keyed for #ty #tyg #wher {
            const ALL: &'static [Self] = &#ty::ALL;
            fn name(self) -> &'static str {
                #ty::name(self)
            }
            fn parse(word: &str) -> ::core::option::Option<Self> {
                #ty::parse(word)
            }
        }
    })
}

enum Kind {
    Key { name: String, default: Option<Box<Expr>>, with: Option<Path>, range: Option<Box<Expr>>, sync: bool },
    Section,
    Look { accent: Option<Box<Expr>>, with: Option<Path> },
    Menubar,
    Keys { all: Expr, ctrl_needs_shift: bool },
    File,
    Plain,
}

fn field_kind(field: &syn::Field) -> syn::Result<Kind> {
    let mut kind = Kind::Plain;
    let mut set = |k: Kind, span: &dyn quote::ToTokens| -> syn::Result<()> {
        if !matches!(kind, Kind::Plain) {
            return Err(syn::Error::new_spanned(span, "one of key, section, look, ai, keys or file per field"));
        }
        kind = k;
        Ok(())
    };
    for a in &field.attrs {
        let p = a.path();
        if p.is_ident("key") {
            let list = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(a.meta.require_list()?.tokens.clone())?;
            let mut it = list.into_iter();
            let name = match it.next() {
                Some(Expr::Lit(ExprLit { lit: Lit::Str(s), .. })) => s.value(),
                other => return Err(syn::Error::new_spanned(other.map(|e| quote!(#e)).unwrap_or_else(|| quote!(#a)), "#[key(\"name\", …)]: the key's name comes first, in quotes")),
            };
            let (mut default, mut with, mut range, mut sync) = (None, None, None, false);
            for e in it {
                match e {
                    Expr::Assign(x) => {
                        let Expr::Path(left) = &*x.left else { return Err(syn::Error::new_spanned(&x.left, "default = …, or with = path")) };
                        if left.path.is_ident("default") {
                            default = Some(x.right.clone());
                        } else if left.path.is_ident("range") {
                            range = Some(x.right.clone());
                        } else if left.path.is_ident("with") {
                            let Expr::Path(right) = &*x.right else { return Err(syn::Error::new_spanned(&x.right, "with = a module with read and write")) };
                            with = Some(right.path.clone());
                        } else {
                            return Err(syn::Error::new_spanned(&x.left, "default = …, range = A..=B or with = path"));
                        }
                    }
                    Expr::Path(p) if p.path.is_ident("sync") => sync = true,
                    other => return Err(syn::Error::new_spanned(other, "default = …, range = A..=B, with = path or sync")),
                }
            }
            set(Kind::Key { name, default, with, range, sync }, a)?;
        } else if p.is_ident("look") {
            let (mut accent, mut with) = (None, None);
            if matches!(a.meta, syn::Meta::List(_)) {
                a.parse_nested_meta(|m| {
                    if m.path.is_ident("accent") {
                        accent = Some(Box::new(m.value()?.parse::<Expr>()?));
                        Ok(())
                    } else if m.path.is_ident("with") {
                        with = Some(m.value()?.parse::<Path>()?);
                        Ok(())
                    } else {
                        Err(m.error("#[look(accent = [R, G, B])], the accent before one is picked, or #[look(with = path)]"))
                    }
                })?;
            }
            set(Kind::Look { accent, with }, a)?;
        } else if p.is_ident("menubar") {
            set(Kind::Menubar, a)?;
        } else if p.is_ident("section") || p.is_ident("ai") {
            set(Kind::Section, a)?;
        } else if p.is_ident("keys") {
            let mut it = a.parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)?.into_iter();
            let Some(all) = it.next() else { return Err(syn::Error::new_spanned(a, "#[keys(ALL)]: the app's actions")) };
            let mut ctrl_needs_shift = false;
            for e in it {
                match e {
                    Expr::Path(p) if p.path.is_ident("ctrl_needs_shift") => ctrl_needs_shift = true,
                    other => return Err(syn::Error::new_spanned(other, "#[keys(ALL)] or #[keys(ALL, ctrl_needs_shift)]")),
                }
            }
            set(Kind::Keys { all, ctrl_needs_shift }, a)?;
        } else if p.is_ident("file") {
            set(Kind::File, a)?;
        }
    }
    Ok(kind)
}

fn settings(input: DeriveInput) -> syn::Result<Tokens> {
    let ty = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(ty, "Settings is for a struct with named fields"));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(ty, "Settings is for a struct with named fields"));
    };
    let (mut program, mut words, mut hold) = (None, false, None);
    let (mut reload, mut path) = (false, None);
    for a in &input.attrs {
        if a.path().is_ident("settings") {
            a.parse_nested_meta(|m| {
                if m.path.is_ident("program") {
                    program = Some(m.value()?.parse::<LitStr>()?);
                    Ok(())
                } else if m.path.is_ident("words") {
                    words = true;
                    Ok(())
                } else if m.path.is_ident("reload") {
                    reload = true;
                    Ok(())
                } else if m.path.is_ident("path") {
                    path = Some(m.value()?.parse::<Path>()?);
                    Ok(())
                } else if m.path.is_ident("hold") {
                    hold = Some(m.value()?.parse::<Expr>()?);
                    Ok(())
                } else {
                    Err(m.error("#[settings(program = \"rivet-name\", words, reload, path = FUNCTION, hold = FLAG)]"))
                }
            })?;
        }
    }
    let Some(program) = program else {
        return Err(syn::Error::new(Span::call_site(), "Settings needs #[settings(program = \"rivet-name\")]: the folder under ~/.config"));
    };
    let file_var = quote!(__file);
    let mut reads = Vec::new();
    let mut writes = Vec::new();
    let mut synced = Vec::new();
    let mut file_field = None;
    for f in &fields.named {
        let id = f.ident.as_ref().expect("named");
        let fty = &f.ty;
        match field_kind(f)? {
            Kind::Key { name, default, with, range, sync } => {
                let default = default.map(|d| quote!(#d)).unwrap_or_else(|| quote!(::core::default::Default::default()));
                let default = match &range {
                    Some(r) => quote!({ let __r = #r; (#default).clamp(*__r.start(), *__r.end()) }),
                    None => default,
                };
                if sync {
                    synced.push(name.clone());
                }
                match with {
                    Some(m) => {
                        reads.push(quote!(#id: #m::read(&#file_var, #name).unwrap_or_else(|| #default)));
                        writes.push(quote!(#m::write(&self.#id, &mut #file_var, #name);));
                    }
                    None if range.is_some() => {
                        reads.push(quote!(#id: <#fty as ::rivet_app::settings::Value>::read(&#file_var, #name).map(|v| { let __r = #range; v.clamp(*__r.start(), *__r.end()) }).unwrap_or_else(|| #default)));
                        writes.push(quote!(::rivet_app::settings::Value::write(&self.#id, &mut #file_var, #name);));
                    }
                    None => {
                        reads.push(quote!(#id: <#fty as ::rivet_app::settings::Value>::read(&#file_var, #name).unwrap_or_else(|| #default)));
                        writes.push(quote!(::rivet_app::settings::Value::write(&self.#id, &mut #file_var, #name);));
                    }
                }
            }
            Kind::Section => {
                reads.push(quote!(#id: <#fty as ::rivet_app::settings::Section>::load(&#file_var)));
                writes.push(quote!(::rivet_app::settings::Section::store(&self.#id, &mut #file_var);));
            }
            Kind::Look { with: Some(read), .. } => {
                reads.push(quote!(#id: #read(&#file_var)));
                writes.push(quote!(::rivet_app::settings::Section::store(&self.#id, &mut #file_var);));
            }
            Kind::Look { accent, .. } => {
                let accent = accent.map(|a| quote!(::core::option::Option::Some(#a))).unwrap_or_else(|| quote!(::core::option::Option::None));
                reads.push(quote!(#id: ::rivet_app::settings::look(&#file_var, #accent)));
                writes.push(quote!(::rivet_app::settings::Section::store(&self.#id, &mut #file_var);));
            }
            Kind::Menubar => {
                reads.push(quote!(#id: ::rivet_app::settings::menubar::read(&#file_var, #program)));
                writes.push(quote!(::rivet_app::settings::menubar::write(self.#id, &mut #file_var, #program);));
            }
            Kind::Keys { all, ctrl_needs_shift } => {
                let rule = ctrl_needs_shift.then(|| quote!(.ctrl_needs_shift()));
                reads.push(quote!(#id: ::rivet_app::settings::Keymap::load(#all, &#file_var) #rule));
                writes.push(quote!(self.#id.store(&mut #file_var);));
            }
            Kind::File => {
                if file_field.is_some() {
                    return Err(syn::Error::new_spanned(f, "one #[file] field"));
                }
                file_field = Some(id.clone());
            }
            Kind::Plain => reads.push(quote!(#id: ::core::default::Default::default())),
        }
    }
    let Some(file) = file_field else {
        return Err(syn::Error::new(Span::call_site(), "Settings needs a #[file] field (rivet_app::settings::File), so lines this version doesn't know are kept"));
    };
    let held = hold.map(|h| quote!(if #h.load(::std::sync::atomic::Ordering::Relaxed) { return; })).unwrap_or_default();
    let (read, write) = match path {
        Some(p) => (quote!(::rivet_app::settings::File::read(&#p())), quote!(write(&#p()))),
        None => (quote!(::rivet_app::settings::File::load(#program)), quote!(save(#program))),
    };
    let before = if reload {
        quote! {
            #held
            self.#file = #read;
            self.store();
        }
    } else {
        quote! {
            self.store();
            #held
        }
    };
    let failed = if words { quote!(::std::eprintln!("{}: {}", #program, crate::I18N.format("error-settings", &{ let mut a = ::rivet_i18n::FluentArgs::new(); a.set("error", ::rivet_i18n::arg(e.to_string())); a }))) } else { quote!(::std::eprintln!("{}: couldn't save the settings: {e}", #program)) };
    let (imp, tyg, wher) = input.generics.split_for_impl();
    Ok(quote! {
        impl #imp #ty #tyg #wher {
            /// The program whose settings these are: `~/.config/PROGRAM/settings`.
            pub const PROGRAM: &'static str = #program;
            /// The keys marked `sync`, which follow the person to their other computers.
            pub const SYNCED: &'static [&'static str] = &[#(#synced),*];

            /// The settings from the file, or the defaults where it's missing.
            pub fn load() -> Self {
                Self::from_file(#read)
            }

            /// The settings from a file already read.
            pub fn from_file(#file_var: ::rivet_app::settings::File) -> Self {
                Self { #(#reads,)* #file: #file_var }
            }

            /// Puts each setting back in the file kept in memory, without writing it.
            pub fn store(&mut self) {
                let mut #file_var = ::core::mem::take(&mut self.#file);
                #(#writes)*
                self.#file = #file_var;
            }

            /// Writes the file; nothing is written in screenshot runs.
            pub fn save(&mut self) {
                #before
                if let ::core::result::Result::Err(e) = self.#file.#write {
                    #failed
                }
            }

            /// The file as it's kept in memory, lines this version doesn't know included.
            pub fn file(&self) -> &::rivet_app::settings::File {
                &self.#file
            }
        }

        impl #imp ::core::default::Default for #ty #tyg #wher {
            fn default() -> Self {
                Self::from_file(::rivet_app::settings::File::default())
            }
        }
    })
}
