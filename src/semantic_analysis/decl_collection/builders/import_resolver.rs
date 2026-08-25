//
//  Copyright 2025-2026 Shuntaro Kasatani
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
//

use crate::{
    DIR_ROOT_FILE_NAME,
    ast_nodes::{Range, compilation_data::CompilerState, namespace_registry::ImportPath},
    error::{ErrorCollector, Ph},
    semantic_analysis::{
        decl_collection::GlobalDeclCollector, namespace_constructor::NameSpaceConstructor,
    },
};
use std::{
    collections::HashSet,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

impl GlobalDeclCollector<'_, '_> {
    /// Resolves import statement.
    pub fn resolve_import(
        &mut self,
        import_path: &ImportPath,
        alias: &Option<String>,
        decl_range: Range,
    ) {
        // Resolve the full absolute path to the program
        let Some((program, full_path)) = self.search_progam(import_path) else {
            self.ec.import_not_found(
                decl_range,
                Ph::GlobalDeclCollection,
                import_path.to_string(),
            );
            return;
        };

        // Determine the name of the namespace. Prioritize the alias if any is given
        let module_name = if let Some(alias) = alias {
            alias.clone()
        } else if let Some(last_component) = import_path.path.last() {
            last_component.clone()
        } else {
            self.ec.invalid_import_name(
                decl_range,
                Ph::GlobalDeclCollection,
                import_path.to_string(),
            );
            return;
        };

        // If the name is already used, throw an error
        if self.is_name_used(&module_name) {
            self.ec
                .duplicate_name(decl_range, Ph::GlobalDeclCollection, &module_name);
        } else {
            // Mark the module name as used
            self.mark_name_used(&module_name);
        }

        // If the path is already in the set of imported paths, skip it and throw an error
        if self.comp_state.active_imports.contains(&full_path) {
            self.ec.cyclic_dependency(
                decl_range,
                Ph::GlobalDeclCollection,
                import_path.to_string(),
            );
            return;
        }

        // If the module has already been compiled but not a cyclic dependency, make a module available in the current namespace and skip compilation
        if let Some(namespace_id) = self.comp_state.imported_paths.get(&full_path) {
            self.prog_ctx.namespace_registry.add_namespace_alias(
                module_name,
                *namespace_id,
                self.current_namespace,
            );
            return;
        }

        // Compile the imported program and collect errors in it
        let child_ec = self.compile_imported_program(program, module_name, full_path);

        // Change the ranges of the errors in the imported program to the import statement
        for mut error in child_ec.records.values().cloned() {
            error.ranges = HashSet::from([decl_range]);
            self.ec.push_error(error);
        }
    }

    fn compile_imported_program(
        &mut self,
        program: String,
        module_name: String,
        full_path: PathBuf,
    ) -> ErrorCollector {
        // Get the parent directory of the imported path and add it to the child search paths
        let mut child_search_paths = self.comp_state.child_search_paths.clone();
        if let Some(parent_path) = full_path.parent() {
            child_search_paths.push(parent_path.to_path_buf());
        }

        // Generate a new namespace for the imported program
        let namespace_id = self
            .prog_ctx
            .namespace_registry
            .register_namespace(module_name, Some(self.current_namespace));
        self.prog_ctx
            .scope_registry
            .create_global_scope(namespace_id);

        // Add the imported path to the set of paths to search for imports
        self.comp_state
            .imported_paths
            .insert(full_path.clone(), namespace_id);

        // Create a new compiler state
        let mut new_active_imports = self.comp_state.active_imports.clone();
        new_active_imports.insert(full_path);
        let comp_state = CompilerState {
            child_search_paths,
            imported_paths: self.comp_state.imported_paths,
            virtual_files: self.comp_state.virtual_files,
            active_imports: new_active_imports,
        };

        // Create a new error collector for the imported program
        let mut ec = ErrorCollector::default();

        // Create a constructor and pass the program to it
        let mut constructor = NameSpaceConstructor::new(
            &mut ec,
            self.prog_ctx,
            self.comp_data,
            comp_state,
            self.builtin_registry,
            namespace_id,
        );
        constructor.set_code(&program);

        // Parse and construct the program
        if let Err(parse_error) = constructor.parse() {
            let offset = parse_error.location.offset;
            self.ec.parse_error(
                Range::n(offset, offset),
                Ph::GlobalDeclCollection,
                parse_error.expected,
            );
            return ec;
        }
        constructor.collect_global_decls();

        ec
    }

    fn search_progam(&mut self, import_path: &ImportPath) -> Option<(String, PathBuf)> {
        for base_path in &self.comp_state.child_search_paths {
            let file_path = base_path.join(import_path.to_path()).with_extension("kasl");

            if let Some(content) = self.get_file_content(&file_path) {
                return Some((content, file_path));
            }

            // If the file with .kasl extension is not found, try to find a directory with the same name and look for a root.kasl file in it
            let root_path = base_path
                .join(import_path.to_path())
                .join(DIR_ROOT_FILE_NAME);
            if let Some(content) = self.get_file_content(&root_path) {
                return Some((content, root_path));
            }
        }

        let import_path_buf = import_path.to_path();
        self.comp_state
            .virtual_files
            .get(&import_path_buf)
            .map(|content| (content.to_string(), import_path_buf))
    }

    fn get_file_content(&self, path: &Path) -> Option<String> {
        if path.is_file() {
            // Open the file
            let mut file = match File::open(path) {
                Err(why) => panic!("couldn't open {}: {}", path.display(), why),
                Ok(file) => file,
            };

            // Get the content string of the file
            let mut str = String::new();
            match file.read_to_string(&mut str) {
                Err(why) => panic!("couldn't read {}: {}", path.display(), why),
                Ok(_) => Some(str),
            }
        } else {
            None
        }
    }
}
