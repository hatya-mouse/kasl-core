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
    ast_nodes::Range,
    error::{EK, ErrorCollector, Phase, Pl, Sv},
};

impl ErrorCollector {
    pub(in crate::semantic_analysis) fn label_for_op_param(&mut self, range: Range, phase: Phase) {
        self.emit(EK::LabelForOpParam, range, phase, Sv::Warning, Pl::None);
    }

    pub(in crate::semantic_analysis) fn def_val_for_op_param(
        &mut self,
        range: Range,
        phase: Phase,
    ) {
        self.emit(EK::DefValForOpParam, range, phase, Sv::Warning, Pl::None);
    }
}
