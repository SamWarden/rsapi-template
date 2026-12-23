use std::{collections::HashMap, fs, path::Path};
use syn::{Ident, ImplItem, Item, Visibility};

#[test]
fn source_layout() {
    for directory in ["src", "migration/src", "tests"] {
        check_directory(Path::new(directory));
    }
}

fn check_directory(directory: &Path) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_directory(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path).unwrap();
            let file = syn::parse_file(&source)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            if path.ends_with("mod.rs") {
                assert!(
                    file.items.iter().all(is_module_export),
                    "{}: mod.rs may only declare modules and re-export items",
                    path.display()
                );
            } else {
                check_module(&path, &file.items);
            }
        }
    }
}

fn is_module_export(item: &Item) -> bool {
    match item {
        Item::Mod(module) => module.content.is_none(),
        Item::Use(import) => !matches!(import.vis, Visibility::Inherited),
        _ => false,
    }
}

fn check_module(path: &Path, items: &[Item]) {
    let mut private_function = None;
    let mut private_methods = HashMap::new();
    for item in items {
        match item {
            Item::Fn(f) => check_order(path, &mut private_function, &f.vis, &f.sig.ident),
            Item::Impl(block) if block.trait_.is_none() => {
                let first_private = private_methods.entry(&block.self_ty).or_default();
                for member in &block.items {
                    if let ImplItem::Fn(f) = member {
                        check_order(path, first_private, &f.vis, &f.sig.ident);
                    }
                }
            }
            Item::Mod(module) if let Some((_, nested)) = &module.content => {
                check_module(path, nested);
            }
            _ => {}
        }
    }
}

fn check_order<'a>(
    path: &Path,
    first_private: &mut Option<&'a Ident>,
    visibility: &Visibility,
    name: &'a Ident,
) {
    if matches!(visibility, Visibility::Inherited) {
        first_private.get_or_insert(name);
    } else if let Some(helper) = first_private {
        panic!(
            "{}: move public `{name}` before private `{helper}`",
            path.display()
        );
    }
}
