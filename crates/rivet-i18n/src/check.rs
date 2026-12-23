//! The checks a crate's test runs on its catalog (Catalog::problems).

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement};

type Messages = BTreeMap<String, BTreeSet<String>>;

pub(crate) fn problems(name: &str, sources: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    let read = |l: &str, src: &str, out: &mut Vec<String>| -> Messages {
        let file = format!("locales/{l}/{name}.ftl");
        let res = match fluent_syntax::parser::parse(src) {
            Ok(r) => r,
            Err((r, errs)) => {
                for e in errs {
                    out.push(format!("{file}: doesn't read at bytes {:?}: {:?}", e.pos, e.kind));
                }
                r
            }
        };
        let mut msgs = Messages::new();
        for e in &res.body {
            if let Entry::Message(m) = e {
                // Variables the note names count as passed, for one a translation uses and
                // English doesn't (a 24-hour clock's hour beside English's 12-hour one).
                let mut vars: BTreeSet<String> = m.comment.iter().flat_map(|c| c.content.iter()).flat_map(|l| l.split('$').skip(1).map(|v| v.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect::<String>())).filter(|v| !v.is_empty()).collect();
                let mut used = BTreeSet::new();
                if let Some(p) = &m.value {
                    pattern_vars(p, &mut used);
                    vars.extend(used);
                } else {
                    out.push(format!("{file}: {} has no value", m.id.name));
                }
                if msgs.insert(m.id.name.to_string(), vars).is_some() {
                    out.push(format!("{file}: {} is there twice", m.id.name));
                }
            }
        }
        msgs
    };
    let Some((_, en_src)) = sources.iter().find(|(l, _)| *l == "en") else {
        return vec![format!("{name}: no English file")];
    };
    let en = read("en", en_src, &mut out);
    for (l, src) in sources.iter().filter(|(l, _)| *l != "en") {
        let file = format!("locales/{l}/{name}.ftl");
        let msgs = read(l, src, &mut out);
        for (id, vars) in &msgs {
            match en.get(id) {
                None => out.push(format!("{file}: {id} isn't in English")),
                Some(en_vars) => {
                    for v in vars.difference(en_vars) {
                        out.push(format!("{file}: {id} uses ${v}, which English doesn't pass"));
                    }
                }
            }
        }
        for id in en.keys().filter(|id| !msgs.contains_key(*id)) {
            out.push(format!("{file}: {id} isn't translated"));
        }
    }
    out
}

fn pattern_vars(p: &Pattern<&str>, out: &mut BTreeSet<String>) {
    for el in &p.elements {
        if let PatternElement::Placeable { expression } = el {
            expr_vars(expression, out);
        }
    }
}

fn expr_vars(e: &Expression<&str>, out: &mut BTreeSet<String>) {
    match e {
        Expression::Select { selector, variants } => {
            inline_vars(selector, out);
            for v in variants {
                pattern_vars(&v.value, out);
            }
        }
        Expression::Inline(i) => inline_vars(i, out),
    }
}

fn inline_vars(i: &InlineExpression<&str>, out: &mut BTreeSet<String>) {
    match i {
        InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_string());
        }
        InlineExpression::FunctionReference { arguments, .. } => args_vars(arguments, out),
        InlineExpression::TermReference { arguments: Some(a), .. } => args_vars(a, out),
        InlineExpression::Placeable { expression } => expr_vars(expression, out),
        _ => {}
    }
}

fn args_vars(a: &CallArguments<&str>, out: &mut BTreeSet<String>) {
    for p in &a.positional {
        inline_vars(p, out);
    }
    for n in &a.named {
        inline_vars(&n.value, out);
    }
}
