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
    ast_nodes::{
        CompilationData, NameSpaceID,
        compilation_data::{CompilerState, ProgramContext},
    },
    builtin::BuiltinRegistry,
    error::ErrorCollector,
    parser::{ParserDeclStmt, kasl_parser},
    semantic_analysis::decl_collection::GlobalDeclCollector,
};
use peg::{error::ParseError, str::LineCol};

/// Constructs a single namespace from a raw source code string.
pub struct NameSpaceConstructor<'a, 'b> {
    ec: &'a mut ErrorCollector,
    prog_ctx: &'a mut ProgramContext,
    comp_data: &'a mut CompilationData,
    comp_state: CompilerState<'b>,
    builtin_registry: &'a BuiltinRegistry,

    code: String,
    decl_stmts: Vec<ParserDeclStmt>,
    namespace_id: NameSpaceID,
}

impl<'a, 'b> NameSpaceConstructor<'a, 'b> {
    pub fn new(
        ec: &'a mut ErrorCollector,
        prog_ctx: &'a mut ProgramContext,
        comp_data: &'a mut CompilationData,
        comp_state: CompilerState<'b>,
        builtin_registry: &'a BuiltinRegistry,
        namespace_id: NameSpaceID,
    ) -> Self {
        Self {
            ec,
            prog_ctx,
            comp_data,
            comp_state,
            builtin_registry,
            code: String::new(),
            decl_stmts: Vec::new(),
            namespace_id,
        }
    }

    pub fn set_code(&mut self, code: &str) {
        self.code = code.to_string();
    }

    // --- PROCESS FUNCTIONS ---

    pub fn parse(&mut self) -> Result<(), ParseError<LineCol>> {
        self.decl_stmts = kasl_parser::parse(&self.code)?;
        Ok(())
    }

    pub fn collect_global_decls(&mut self) {
        let mut global_decl_collector = GlobalDeclCollector::new(
            self.ec,
            self.prog_ctx,
            self.comp_data,
            &mut self.comp_state,
            self.builtin_registry,
            self.namespace_id,
        );
        global_decl_collector.process(&self.decl_stmts);
    }
}
