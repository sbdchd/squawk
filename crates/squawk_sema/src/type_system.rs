use rustc_hash::FxHashSet;
use smallvec::{SmallVec, smallvec};
use squawk_rowan::TextRange;

use crate::{
    inheritance_graph::InheritanceGraph,
    interner::Name,
    ir::{
        CastContext, CastId, CastMethod, CastTypes, Function, FunctionId, FunctionKind, Operand,
        Operator, OperatorId, Param, ParamMode, Resolution, Substitution, Ty,
        TypeCategory as Category, TypeId, TypeKind,
    },
    semantic_index::IndexData,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ArgType {
    Known(Ty),
    UnknownLiteral,
    #[default]
    Untyped,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CallArg {
    pub(crate) name: Option<Name>,
    pub(crate) ty: ArgType,
    pub(crate) variadic: bool,
}

impl CallArg {
    pub(crate) fn positional(ty: ArgType) -> CallArg {
        CallArg {
            ty,
            ..CallArg::default()
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum CallMismatch {
    ArgCount(ArgCount),
    UnknownName { arg: usize },
    PositionalAndNamed { arg: usize },
    Missing(SmallVec<[MissingParam; 2]>),
    UnlabeledVariadic { arg: usize, fixable: bool },
    ArgType(ArgMismatch),
}

#[derive(Debug, Clone)]
pub(crate) struct ArgCount {
    pub(crate) min: usize,
    pub(crate) max: usize,
    pub(crate) missing: SmallVec<[MissingParam; 2]>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MissingParam {
    pub(crate) name: Option<Name>,
    pub(crate) position: usize,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ArgMismatch {
    pub(crate) position: usize,
    pub(crate) found: Ty,
    pub(crate) expected: Ty,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct TypeMismatch {
    pub(crate) left: Ty,
    pub(crate) right: Ty,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CommonMismatch {
    pub(crate) mismatch: TypeMismatch,
    pub(crate) range: Option<TextRange>,
}

#[derive(Clone, Copy)]
struct CommonInput {
    ty: Ty,
    range: Option<TextRange>,
}

pub(crate) struct CommonType {
    common: Option<Ty>,
    untyped: bool,
    all_unknown: bool,
    has_unknown: bool,
    inputs: SmallVec<[CommonInput; 4]>,
}

impl CommonType {
    pub(crate) fn empty() -> CommonType {
        CommonType {
            common: None,
            untyped: false,
            all_unknown: true,
            has_unknown: false,
            inputs: SmallVec::new(),
        }
    }

    pub(crate) fn new(start: ArgType) -> CommonType {
        let mut common = CommonType::empty();
        match start {
            ArgType::Known(ty) => {
                common.all_unknown = false;
                common.common = Some(ty);
                common.inputs.push(CommonInput { ty, range: None });
            }
            ArgType::UnknownLiteral => common.has_unknown = true,
            ArgType::Untyped => {
                common.all_unknown = false;
                common.untyped = true;
            }
        }
        common
    }

    pub(crate) fn push(
        &mut self,
        types: &TypeSystem<'_>,
        arg: ArgType,
        range: Option<TextRange>,
    ) -> Option<TypeMismatch> {
        let mut mismatch = None;
        match arg {
            ArgType::Known(ty) => {
                self.all_unknown = false;
                self.inputs.push(CommonInput { ty, range });
                self.common = match self.common {
                    Some(common) => match types.common_type_step(common, ty) {
                        CommonTypeResult::Found(found) => Some(found),
                        CommonTypeResult::Unknown => types.find_common_type(common, ty),
                        CommonTypeResult::Mismatch => {
                            mismatch = Some(TypeMismatch {
                                left: common,
                                right: ty,
                            });
                            None
                        }
                    },
                    None if self.untyped => None,
                    None => Some(ty),
                };
                self.untyped |= self.common.is_none();
            }
            ArgType::UnknownLiteral => self.has_unknown = true,
            ArgType::Untyped => {
                self.all_unknown = false;
                self.untyped = true;
            }
        }
        mismatch
    }

    pub(crate) fn verify(&self, types: &TypeSystem<'_>) -> Option<CommonMismatch> {
        if self.untyped || self.all_unknown {
            return None;
        }
        let common = self.candidate(types)?;
        self.inputs.iter().find_map(|input| {
            types
                .coerce(input.ty, common)
                .is_none()
                .then_some(CommonMismatch {
                    mismatch: TypeMismatch {
                        left: common,
                        right: input.ty,
                    },
                    range: input.range,
                })
        })
    }

    pub(crate) fn finish(self, types: &TypeSystem<'_>) -> ArgType {
        if self.untyped {
            return ArgType::Untyped;
        }
        if self.all_unknown {
            return ArgType::UnknownLiteral;
        }
        let Some(common) = self.candidate(types) else {
            return ArgType::Untyped;
        };
        if self
            .inputs
            .iter()
            .any(|input| types.coerce(input.ty, common).is_none())
        {
            return ArgType::Untyped;
        }
        ArgType::Known(common)
    }

    pub(crate) fn resolve(self, types: &TypeSystem<'_>) -> Option<Ty> {
        match self.finish(types) {
            ArgType::Known(ty) => Some(ty),
            ArgType::UnknownLiteral => types.builtin_types.text.map(Ty::Type),
            ArgType::Untyped => None,
        }
    }

    fn candidate(&self, types: &TypeSystem<'_>) -> Option<Ty> {
        if self.has_unknown {
            self.common.and_then(|ty| types.index.base_type(ty))
        } else {
            self.common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Coercion {
    Yes,
    No,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CoercionPath {
    Binary,
    Function,
    InOut,
    Array,
    Missing,
    Unknown,
}

fn cast_rank(context: CastContext) -> u8 {
    match context {
        CastContext::Implicit => 0,
        CastContext::Assignment => 1,
        CastContext::Explicit => 2,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommonTypeResult {
    Found(Ty),
    Mismatch,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Match {
    Exact,
    DomainBase,
    Implicit,
    Polymorphic,
    UnknownLiteral,
    Uncertain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PseudoInput {
    Accepted,
    RejectsLiterals,
    RejectsAll,
    NoUnknownCast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pseudo {
    Any,
    AnyElement,
    AnyArray,
    AnyNonArray,
    AnyEnum,
    AnyRange,
    AnyMultirange,
    AnyCompatible,
    AnyCompatibleArray,
    AnyCompatibleNonArray,
    AnyCompatibleRange,
    AnyCompatibleMultirange,
    Record,
}

#[derive(Debug, Clone, Copy, Default)]
struct Polymorphic {
    element: Option<Ty>,
    array: Option<Ty>,
    range: Option<Ty>,
    multirange: Option<Ty>,
    compatible: Option<Ty>,
    compatible_range: Option<Ty>,
    compatible_multirange: Option<Ty>,
    has_compatible_range: bool,
    uncertain: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PolymorphicConstraint {
    ExpectedNonArray { pseudo: Ty, ty: Ty },
    ExpectedEnum { pseudo: Ty, ty: Ty },
    Undetermined { pseudo: Ty },
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BuiltinTypes {
    anyelement: Option<TypeId>,
    anycompatible: Option<TypeId>,
    text: Option<TypeId>,
    record: Option<TypeId>,
}

impl BuiltinTypes {
    pub(crate) fn record(self) -> Option<Ty> {
        self.record.map(Ty::Type)
    }

    pub(crate) fn new(index: &mut IndexData, pg_catalog: Name) -> BuiltinTypes {
        let mut find = |name: &str| {
            let name = index.names.intern(name);
            index.types.named(pg_catalog, name).next()
        };
        BuiltinTypes {
            anyelement: find("anyelement"),
            anycompatible: find("anycompatible"),
            text: find("text"),
            record: find("record"),
        }
    }
}

pub(crate) struct DefaultConflict {
    pub(crate) param: Ty,
    pub(crate) resolved: Ty,
    pub(crate) default: Ty,
    pub(crate) name: Option<Name>,
    pub(crate) position: usize,
}

struct Binding {
    params: SmallVec<[Option<Ty>; 4]>,
    assigned: SmallVec<[bool; 8]>,
}

struct BoundCall {
    params: SmallVec<[Option<Ty>; 4]>,
    args: SmallVec<[CallArg; 4]>,
}

struct Candidate<Id> {
    id: Id,
    params: SmallVec<[Option<Ty>; 4]>,
    matches: SmallVec<[Match; 4]>,
}

type Viable<Id> = SmallVec<[Candidate<Id>; 16]>;

struct OperatorViable {
    exact: Option<OperatorId>,
    viable: Viable<OperatorId>,
    args: SmallVec<[CallArg; 2]>,
}

pub(crate) struct TypeSystem<'a> {
    index: &'a IndexData,
    pg_catalog: Name,
    builtin_types: BuiltinTypes,
    dropped_casts: &'a FxHashSet<CastId>,
    inheritances: &'a InheritanceGraph,
    polymorphic_body: bool,
}

impl<'a> TypeSystem<'a> {
    pub(crate) fn new(
        index: &'a IndexData,
        pg_catalog: Name,
        builtin_types: BuiltinTypes,
        dropped_casts: &'a FxHashSet<CastId>,
        inheritances: &'a InheritanceGraph,
        polymorphic_body: bool,
    ) -> TypeSystem<'a> {
        TypeSystem {
            index,
            pg_catalog,
            builtin_types,
            dropped_casts,
            inheritances,
            polymorphic_body,
        }
    }

    pub(crate) fn resolve_function(
        &self,
        candidates: impl Iterator<Item = FunctionId>,
        args: &[CallArg],
    ) -> Resolution {
        let mut viable = self.viable_functions(candidates, args);
        self.choose(&mut viable, args, Resolution::Function)
    }

    pub(crate) fn tied_functions(
        &self,
        candidates: impl Iterator<Item = FunctionId>,
        args: &[CallArg],
    ) -> impl Iterator<Item = FunctionId> {
        let mut viable = self.viable_functions(candidates, args);
        if !matches!(
            self.choose(&mut viable, args, Resolution::Function),
            Resolution::Ambiguous
        ) {
            viable.clear();
        }
        viable.into_iter().map(|candidate| candidate.id)
    }

    fn viable_functions(
        &self,
        candidates: impl Iterator<Item = FunctionId>,
        args: &[CallArg],
    ) -> Viable<FunctionId> {
        let mut viable: Viable<FunctionId> = SmallVec::new();
        for id in candidates {
            let function = &self.index.functions[id];
            let Some(candidate) = self
                .bind(function, args)
                .and_then(|params| self.candidate(id, params, args))
            else {
                continue;
            };
            if viable
                .iter()
                .any(|other| self.is_shadowed_by(&candidate, other, args))
            {
                continue;
            }
            viable.retain(|other| !self.variadic_shadowed_by(other, &candidate, args));
            viable.push(candidate);
        }
        viable
    }

    fn is_shadowed_by(
        &self,
        candidate: &Candidate<FunctionId>,
        existing: &Candidate<FunctionId>,
        args: &[CallArg],
    ) -> bool {
        let candidate_fn = &self.index.functions[candidate.id];
        let existing_fn = &self.index.functions[existing.id];
        let same_effective =
            existing.params == candidate.params && existing.params.iter().all(Option::is_some);
        if existing_fn.schema != candidate_fn.schema {
            same_effective || self.same_signature(existing_fn, candidate_fn)
        } else {
            (self.same_signature(existing_fn, candidate_fn)
                && self.same_input_types(existing_fn, candidate_fn))
                || self.variadic_shadowed_by(candidate, existing, args)
        }
    }

    fn variadic_shadowed_by(
        &self,
        variadic: &Candidate<FunctionId>,
        non_variadic: &Candidate<FunctionId>,
        args: &[CallArg],
    ) -> bool {
        let variadic_fn = &self.index.functions[variadic.id];
        let non_variadic_fn = &self.index.functions[non_variadic.id];
        variadic.params == non_variadic.params
            && variadic.params.iter().all(Option::is_some)
            && variadic_fn.schema == non_variadic_fn.schema
            && self.expands_variadic(variadic_fn, args)
            && !self.expands_variadic(non_variadic_fn, args)
    }

    fn expands_variadic(&self, function: &Function, args: &[CallArg]) -> bool {
        if args.iter().any(|arg| arg.variadic) {
            return false;
        }
        let mut count = 0;
        let mut last_variadic = false;
        for param in self.inputs(function) {
            count += 1;
            last_variadic = param.mode == ParamMode::Variadic;
        }
        last_variadic && args.len() >= count
    }

    pub(crate) fn resolve_operator(
        &self,
        candidates: impl Iterator<Item = (OperatorId, &'a Operator)>,
        left: Option<ArgType>,
        right: Option<ArgType>,
    ) -> Resolution {
        let OperatorViable {
            exact,
            mut viable,
            args,
        } = self.viable_operators(candidates, left, right);
        if let Some(id) = exact {
            return Resolution::Operator(id);
        }
        self.choose(&mut viable, &args, Resolution::Operator)
    }

    pub(crate) fn tied_operators(
        &self,
        candidates: impl Iterator<Item = (OperatorId, &'a Operator)>,
        left: Option<ArgType>,
        right: Option<ArgType>,
    ) -> impl Iterator<Item = OperatorId> {
        let OperatorViable {
            exact,
            mut viable,
            args,
        } = self.viable_operators(candidates, left, right);
        if exact.is_some()
            || !matches!(
                self.choose(&mut viable, &args, Resolution::Operator),
                Resolution::Ambiguous
            )
        {
            viable.clear();
        }
        viable.into_iter().map(|candidate| candidate.id)
    }

    fn viable_operators(
        &self,
        candidates: impl Iterator<Item = (OperatorId, &'a Operator)>,
        left: Option<ArgType>,
        right: Option<ArgType>,
    ) -> OperatorViable {
        let args: SmallVec<[CallArg; 2]> = [left, right]
            .into_iter()
            .flatten()
            .map(|ty| CallArg {
                ty,
                ..CallArg::default()
            })
            .collect();
        let assumed = match (left, right) {
            (Some(ArgType::Known(ty)), Some(ArgType::UnknownLiteral))
            | (Some(ArgType::UnknownLiteral), Some(ArgType::Known(ty))) => Some(ty),
            (Some(_) | None, Some(_) | None) => None,
        };
        let assumed_base = assumed
            .and_then(|ty| self.index.base_type(ty))
            .filter(|base| Some(*base) != assumed);
        let mut exact = None;
        let mut exact_base = None;
        let mut viable: Viable<OperatorId> = SmallVec::new();
        for (id, operator) in candidates {
            if (operator.left == Operand::None) != left.is_none()
                || (operator.right == Operand::None) != right.is_none()
            {
                continue;
            }
            let both = |ty: Option<Ty>| {
                ty.is_some_and(|ty| {
                    operator.left == Operand::Ty(ty) && operator.right == Operand::Ty(ty)
                })
            };
            if exact.is_none() && both(assumed) {
                exact = Some(id);
            }
            if exact_base.is_none() && both(assumed_base) {
                exact_base = Some(id);
            }
            let params = [operator.left, operator.right]
                .into_iter()
                .filter_map(|operand| match operand {
                    Operand::None => None,
                    Operand::Unknown => Some(None),
                    Operand::Ty(ty) => Some(Some(ty)),
                })
                .collect();
            let Some(candidate) = self.candidate(id, params, &args) else {
                continue;
            };
            if viable.iter().any(|other| {
                let other = &self.index.operators[other.id];
                other.left == operator.left && other.right == operator.right
            }) {
                continue;
            }
            viable.push(candidate);
        }
        OperatorViable {
            exact: exact.or(exact_base),
            viable,
            args,
        }
    }

    fn choose<Id: Copy>(
        &self,
        viable: &mut Viable<Id>,
        args: &[CallArg],
        resolution: impl Fn(Id) -> Resolution,
    ) -> Resolution {
        if viable.is_empty() {
            return Resolution::Unresolved;
        }
        if viable
            .iter()
            .any(|candidate| candidate.matches.iter().all(|m| *m == Match::Exact))
        {
            viable.retain(|candidate| candidate.matches.iter().all(|m| *m == Match::Exact));
        }
        retain_max(viable, |candidate| {
            candidate
                .matches
                .iter()
                .zip(&candidate.params)
                .filter(|(m, param)| match m {
                    Match::DomainBase => true,
                    Match::Exact => param.is_none_or(|param| !self.is_domain(param)),
                    Match::Implicit
                    | Match::Polymorphic
                    | Match::UnknownLiteral
                    | Match::Uncertain => false,
                })
                .count()
        });
        retain_max(viable, |candidate| {
            candidate
                .matches
                .iter()
                .zip(&candidate.params)
                .zip(args)
                .filter(|((m, param), arg)| {
                    **m == Match::Implicit
                        && matches!(
                            arg.ty,
                            ArgType::Known(input)
                                if param.is_some_and(|param| {
                                    self.is_preferred_in_category(param, input)
                                })
                        )
                })
                .count()
        });
        self.resolve_unknown_literals(viable, args);
        self.assume_known_type(viable, args);
        match viable.as_slice() {
            [candidate] => resolution(candidate.id),
            _ if viable
                .iter()
                .any(|candidate| candidate.matches.contains(&Match::Uncertain)) =>
            {
                Resolution::Unknown
            }
            _ => Resolution::Ambiguous,
        }
    }

    pub(crate) fn mismatch(&self, function: &Function, args: &[CallArg]) -> Option<CallMismatch> {
        let inputs: SmallVec<[&Param; 8]> = self.inputs(function).collect();
        let variadic = inputs
            .last()
            .is_some_and(|param| param.mode == ParamMode::Variadic);
        let fixed = inputs.len() - usize::from(variadic);
        let min = inputs.iter().filter(|param| !param.has_default).count();
        let max = if variadic && !args.iter().any(|arg| arg.variadic) {
            usize::MAX
        } else {
            inputs.len()
        };
        let named = args.iter().any(|arg| arg.name.is_some());
        if !named && (args.len() < min || args.len() > max) {
            let missing = inputs
                .iter()
                .enumerate()
                .skip(args.len())
                .filter(|(_, param)| !param.has_default)
                .map(|(position, param)| MissingParam {
                    name: param.name,
                    position,
                })
                .collect();
            return Some(CallMismatch::ArgCount(ArgCount { min, max, missing }));
        }
        let mut assigned: SmallVec<[bool; 8]> = smallvec![false; inputs.len()];
        let mut params: SmallVec<[Option<Ty>; 8]> = SmallVec::with_capacity(args.len());
        let mut seen_named = false;
        for (i, arg) in args.iter().enumerate() {
            let position = match arg.name {
                Some(name) => {
                    seen_named = true;
                    let Some(position) = inputs.iter().position(|param| param.name == Some(name))
                    else {
                        return Some(CallMismatch::UnknownName { arg: i });
                    };
                    if assigned[position] {
                        return Some(CallMismatch::PositionalAndNamed { arg: i });
                    }
                    position
                }
                None if seen_named => return None,
                None if i < fixed => i,
                None if variadic => fixed,
                None => {
                    return Some(CallMismatch::ArgCount(ArgCount {
                        min,
                        max,
                        missing: smallvec![],
                    }));
                }
            };
            let param = inputs[position];
            if param.mode == ParamMode::Variadic && arg.name.is_some() && !arg.variadic {
                let fixable = i + 1 == args.len()
                    && param.ty.is_some()
                    && self.arg_match(arg.ty, param.ty).is_some();
                return Some(CallMismatch::UnlabeledVariadic { arg: i, fixable });
            }
            assigned[position] = true;
            let ty = match (param.mode, arg.name, arg.variadic) {
                (ParamMode::Variadic, None, false) => {
                    param.ty.and_then(|ty| self.variadic_element(ty))
                }
                (ParamMode::In | ParamMode::Out | ParamMode::InOut | ParamMode::Variadic, _, _) => {
                    param.ty
                }
            };
            params.push(ty);
        }
        let missing: SmallVec<[MissingParam; 2]> = inputs
            .iter()
            .zip(&assigned)
            .enumerate()
            .filter(|(_, (param, assigned))| !**assigned && !param.has_default)
            .map(|(position, (param, _))| MissingParam {
                name: param.name,
                position,
            })
            .collect();
        if !missing.is_empty() {
            return Some(CallMismatch::Missing(missing));
        }
        args.iter()
            .zip(&params)
            .enumerate()
            .find_map(|(position, (arg, param))| {
                let ArgType::Known(found) = arg.ty else {
                    return None;
                };
                let expected = (*param)?;
                self.coerce(found, expected)
                    .is_none()
                    .then_some(CallMismatch::ArgType(ArgMismatch {
                        position,
                        found,
                        expected,
                    }))
            })
    }

    pub(crate) fn missing_array_type(&self, function: &Function, args: &[CallArg]) -> Option<Ty> {
        let bound = self.bind_with_defaults(function, args)?;
        let solution = self.solve(&bound.params, &bound.args)?;
        if solution.uncertain {
            return None;
        }
        let missing_element = solution.element.filter(|ty| array_of(*ty).is_none());
        let missing_compatible = solution.compatible.filter(|ty| array_of(*ty).is_none());
        if missing_element.is_none() && missing_compatible.is_none() {
            return None;
        }
        let inputs: SmallVec<[&Param; 8]> = self.inputs(function).collect();
        let variadic = inputs
            .last()
            .filter(|param| param.mode == ParamMode::Variadic)
            .and_then(|param| param.ty)
            .and_then(|ty| self.pseudo(ty))
            .filter(|_| {
                args.iter()
                    .enumerate()
                    .any(|(i, arg)| arg.name.is_none() && !arg.variadic && i + 1 >= inputs.len())
            });
        let has_unknown_anyarray = bound.params.iter().zip(&bound.args).any(|(param, arg)| {
            param.and_then(|ty| self.pseudo(ty)) == Some(Pseudo::AnyArray)
                && arg.ty == ArgType::UnknownLiteral
        });
        let has_compat_array = bound
            .params
            .iter()
            .any(|param| param.and_then(|ty| self.pseudo(ty)) == Some(Pseudo::AnyCompatibleArray));
        let ret = function.ret.and_then(|ty| self.pseudo(ty));
        let has_column = |pseudo: Pseudo| {
            function.columns.is_some_and(|columns| {
                columns.range.iter().any(|id| {
                    self.index.columns[id].ty.and_then(|ty| self.pseudo(ty)) == Some(pseudo)
                })
            })
        };
        let needs_array = |pseudo: Pseudo, param_needs_array: bool| {
            variadic == Some(pseudo)
                || param_needs_array
                || ret == Some(pseudo)
                || has_column(pseudo)
        };
        if let Some(element) = missing_element
            && needs_array(Pseudo::AnyArray, has_unknown_anyarray)
        {
            return Some(element);
        }
        if let Some(element) = missing_compatible
            && needs_array(Pseudo::AnyCompatibleArray, has_compat_array)
        {
            return Some(element);
        }
        None
    }

    pub(crate) fn undetermined_anyarray(&self, function: &Function, args: &[CallArg]) -> bool {
        let Some(bound) = self.bind_with_defaults(function, args) else {
            return false;
        };
        let is_element_family = |ty: Ty| {
            matches!(
                self.pseudo(ty),
                Some(
                    Pseudo::AnyElement
                        | Pseudo::AnyArray
                        | Pseudo::AnyNonArray
                        | Pseudo::AnyEnum
                        | Pseudo::AnyRange
                        | Pseudo::AnyMultirange
                )
            )
        };
        let has_anyarray_arg = bound.params.iter().zip(&bound.args).any(|(param, arg)| {
            param.is_some_and(|param| self.pseudo(param) == Some(Pseudo::AnyArray))
                && matches!(arg.ty, ArgType::Known(ty) if self.pseudo(ty) == Some(Pseudo::AnyArray))
        });
        if !has_anyarray_arg {
            return false;
        }
        let polymorphic_args = bound
            .params
            .iter()
            .filter(|param| param.is_some_and(is_element_family))
            .count();
        let ret_needs_element = function.ret.is_some_and(|ret| {
            is_element_family(ret) && self.pseudo(ret) != Some(Pseudo::AnyArray)
        });
        polymorphic_args != 1 || ret_needs_element
    }

    pub(crate) fn polymorphic_constraint(
        &self,
        function: &Function,
        args: &[CallArg],
    ) -> Option<PolymorphicConstraint> {
        let bound = self.bind_with_defaults(function, args)?;
        let solution = self
            .solve(&bound.params, &bound.args)
            .filter(|solution| !solution.uncertain)?;
        for ty in function.ret.into_iter().chain(
            function
                .columns
                .into_iter()
                .flat_map(|columns| columns.range)
                .filter_map(|id| self.index.columns[id].ty),
        ) {
            match self.pseudo(ty) {
                Some(Pseudo::AnyNonArray) => {
                    if let Some(element) = solution.element
                        && self.is_array(element)
                    {
                        return Some(PolymorphicConstraint::ExpectedNonArray {
                            pseudo: ty,
                            ty: element,
                        });
                    }
                }
                Some(Pseudo::AnyEnum) => {
                    if let Some(element) = solution.element
                        && !self.is_enum(element)
                    {
                        return Some(PolymorphicConstraint::ExpectedEnum {
                            pseudo: ty,
                            ty: element,
                        });
                    }
                }
                Some(Pseudo::AnyCompatibleNonArray) => {
                    if let Some(compatible) = solution.compatible
                        && self.is_array(compatible)
                    {
                        return Some(PolymorphicConstraint::ExpectedNonArray {
                            pseudo: ty,
                            ty: compatible,
                        });
                    }
                }
                Some(
                    Pseudo::Any
                    | Pseudo::AnyElement
                    | Pseudo::AnyArray
                    | Pseudo::AnyRange
                    | Pseudo::AnyMultirange
                    | Pseudo::AnyCompatible
                    | Pseudo::AnyCompatibleArray
                    | Pseudo::AnyCompatibleRange
                    | Pseudo::AnyCompatibleMultirange
                    | Pseudo::Record,
                )
                | None => {}
            }
        }
        if solution.has_compatible_range
            && solution.compatible_range.is_none()
            && !bound.args.iter().any(|arg| arg.ty == ArgType::Untyped)
        {
            for ty in bound
                .params
                .iter()
                .flatten()
                .copied()
                .chain(function.ret)
                .chain(
                    function
                        .columns
                        .into_iter()
                        .flat_map(|columns| columns.range)
                        .filter_map(|id| self.index.columns[id].ty),
                )
            {
                if matches!(
                    self.pseudo(ty),
                    Some(Pseudo::AnyCompatibleRange | Pseudo::AnyCompatibleMultirange)
                ) {
                    return Some(PolymorphicConstraint::Undetermined { pseudo: ty });
                }
            }
        }
        None
    }

    pub(crate) fn return_type(&self, function: &Function, args: &[CallArg]) -> Option<Ty> {
        let ret = function.ret?;
        let Some(pseudo) = self.pseudo(ret) else {
            return Some(ret);
        };
        let bound = self.bind_with_defaults(function, args)?;
        let solution = self.solve(&bound.params, &bound.args)?;
        if solution.uncertain {
            return None;
        }
        match pseudo {
            Pseudo::Any | Pseudo::Record => Some(ret),
            Pseudo::AnyElement
            | Pseudo::AnyNonArray
            | Pseudo::AnyEnum
            | Pseudo::AnyArray
            | Pseudo::AnyRange
            | Pseudo::AnyMultirange
            | Pseudo::AnyCompatible
            | Pseudo::AnyCompatibleNonArray
            | Pseudo::AnyCompatibleArray
            | Pseudo::AnyCompatibleRange
            | Pseudo::AnyCompatibleMultirange => self.resolve_pseudo(pseudo, &solution),
        }
    }

    pub(crate) fn substitutions(
        &self,
        function: &Function,
        args: &[CallArg],
    ) -> SmallVec<[Substitution; 2]> {
        let mut pseudos: SmallVec<[(Ty, Pseudo); 2]> = smallvec![];
        for ty in function
            .params
            .iter()
            .filter_map(|id| self.index.params[id].ty)
            .chain(function.ret)
            .chain(
                function
                    .columns
                    .into_iter()
                    .flat_map(|columns| columns.range)
                    .filter_map(|id| self.index.columns[id].ty),
            )
        {
            if let Some(pseudo) = self.pseudo(ty)
                && !matches!(pseudo, Pseudo::Any | Pseudo::Record)
                && !pseudos.iter().any(|&(seen, _)| seen == ty)
            {
                pseudos.push((ty, pseudo));
            }
        }
        if pseudos.is_empty() {
            return smallvec![];
        }
        let Some(bound) = self.bind_with_defaults(function, args) else {
            return smallvec![];
        };
        let Some(solution) = self
            .solve(&bound.params, &bound.args)
            .filter(|solution| !solution.uncertain)
        else {
            return smallvec![];
        };
        pseudos
            .into_iter()
            .filter_map(|(param, pseudo)| {
                Some(Substitution {
                    param,
                    ty: self.resolve_pseudo(pseudo, &solution)?,
                })
            })
            .collect()
    }

    fn resolve_pseudo(&self, pseudo: Pseudo, solution: &Polymorphic) -> Option<Ty> {
        let compatible = || {
            solution.compatible.or_else(|| {
                (!solution.has_compatible_range)
                    .then(|| self.builtin_types.text.map(Ty::Type))
                    .flatten()
            })
        };
        match pseudo {
            Pseudo::Any | Pseudo::Record => None,
            Pseudo::AnyElement => solution.element,
            Pseudo::AnyNonArray => solution.element.filter(|&ty| !self.is_array(ty)),
            Pseudo::AnyEnum => solution.element.filter(|&ty| self.is_enum(ty)),
            Pseudo::AnyArray => solution.array.or_else(|| array_of(solution.element?)),
            Pseudo::AnyRange => solution.range,
            Pseudo::AnyMultirange => solution
                .multirange
                .or_else(|| self.multirange_of(solution.range?)),
            Pseudo::AnyCompatible => compatible(),
            Pseudo::AnyCompatibleNonArray => compatible().filter(|&ty| !self.is_array(ty)),
            Pseudo::AnyCompatibleArray => array_of(compatible()?),
            Pseudo::AnyCompatibleRange => solution.compatible_range,
            Pseudo::AnyCompatibleMultirange => solution
                .compatible_multirange
                .or_else(|| self.multirange_of(solution.compatible_range?)),
        }
    }

    pub(crate) fn polymorphic_result_determined(&self, function: &Function, result: Ty) -> bool {
        let inputs: &[Pseudo] = match self.pseudo(result) {
            Some(Pseudo::AnyRange | Pseudo::AnyMultirange) => {
                &[Pseudo::AnyRange, Pseudo::AnyMultirange]
            }
            Some(Pseudo::AnyCompatibleRange | Pseudo::AnyCompatibleMultirange) => {
                &[Pseudo::AnyCompatibleRange, Pseudo::AnyCompatibleMultirange]
            }
            Some(Pseudo::AnyElement | Pseudo::AnyArray | Pseudo::AnyNonArray | Pseudo::AnyEnum) => {
                &[
                    Pseudo::AnyElement,
                    Pseudo::AnyArray,
                    Pseudo::AnyNonArray,
                    Pseudo::AnyEnum,
                    Pseudo::AnyRange,
                    Pseudo::AnyMultirange,
                ]
            }
            Some(
                Pseudo::AnyCompatible | Pseudo::AnyCompatibleArray | Pseudo::AnyCompatibleNonArray,
            ) => &[
                Pseudo::AnyCompatible,
                Pseudo::AnyCompatibleArray,
                Pseudo::AnyCompatibleNonArray,
                Pseudo::AnyCompatibleRange,
                Pseudo::AnyCompatibleMultirange,
            ],
            Some(Pseudo::Any | Pseudo::Record) | None => return true,
        };
        self.inputs(function).any(|param| {
            param
                .ty
                .and_then(|ty| self.pseudo(ty))
                .is_some_and(|pseudo| inputs.contains(&pseudo))
        })
    }

    pub(crate) fn polymorphic_inputs_all_unknown(
        &self,
        function: &Function,
        args: &[CallArg],
    ) -> bool {
        let Some(bound) = self.bind_with_defaults(function, args) else {
            return false;
        };
        let mut unknown = false;
        for (param, arg) in bound.params.iter().zip(&bound.args) {
            let Some(pseudo) = param.and_then(|param| self.pseudo(param)) else {
                continue;
            };
            match pseudo {
                Pseudo::AnyElement
                | Pseudo::AnyArray
                | Pseudo::AnyNonArray
                | Pseudo::AnyEnum
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange => {}
                Pseudo::Any
                | Pseudo::Record
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleArray
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange => continue,
            }
            match arg.ty {
                ArgType::UnknownLiteral => unknown = true,
                ArgType::Known(_) | ArgType::Untyped => return false,
            }
        }
        unknown
    }

    pub(crate) fn arg_types(
        &self,
        function: &Function,
        args: &[CallArg],
    ) -> Option<SmallVec<[Option<Ty>; 4]>> {
        let mut bound = self.bind_with_defaults(function, args)?;
        if bound
            .params
            .iter()
            .take(args.len())
            .flatten()
            .all(|param| self.pseudo(*param).is_none())
        {
            bound.params.truncate(args.len());
            return Some(bound.params);
        }
        let solution = self.solve(&bound.params, &bound.args)?;
        bound.params.truncate(args.len());
        for param in &mut bound.params {
            let Some(pseudo) = param.and_then(|ty| self.pseudo(ty)) else {
                continue;
            };
            *param = match pseudo {
                Pseudo::Record => *param,
                _ if solution.uncertain => None,
                Pseudo::AnyElement | Pseudo::AnyNonArray | Pseudo::AnyEnum => solution.element,
                Pseudo::AnyCompatible | Pseudo::AnyCompatibleNonArray => solution.compatible,
                Pseudo::AnyArray => solution
                    .array
                    .or_else(|| solution.element.map(|element| element.array())),
                Pseudo::AnyRange => solution.range,
                Pseudo::AnyMultirange => solution.multirange,
                Pseudo::AnyCompatibleArray => {
                    solution.compatible.map(|compatible| compatible.array())
                }
                Pseudo::AnyCompatibleRange => solution.compatible_range,
                Pseudo::AnyCompatibleMultirange => solution.compatible_multirange,
                Pseudo::Any => None,
            };
        }
        Some(bound.params)
    }

    fn candidate<Id>(
        &self,
        id: Id,
        params: SmallVec<[Option<Ty>; 4]>,
        args: &[CallArg],
    ) -> Option<Candidate<Id>> {
        let matches = args
            .iter()
            .zip(&params)
            .map(|(arg, param)| self.arg_match(arg.ty, *param))
            .collect::<Option<_>>()?;
        self.solve(&params, args)?;
        Some(Candidate {
            id,
            params,
            matches,
        })
    }

    pub(crate) fn is_record(&self, ty: Ty) -> bool {
        self.pseudo(ty) == Some(Pseudo::Record)
    }

    pub(crate) fn accepts_record(&self, function: &Function) -> bool {
        let Some(param) = self.inputs(function).next() else {
            return false;
        };
        let Some(ty) = param.ty else {
            return true;
        };
        match self.pseudo(ty) {
            Some(
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyNonArray
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::Record,
            ) => true,
            Some(Pseudo::AnyArray | Pseudo::AnyCompatibleArray) => {
                param.mode == ParamMode::Variadic
            }
            Some(
                Pseudo::AnyEnum
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange,
            ) => false,
            None => self.category(ty) == Some(Category::Composite),
        }
    }

    fn inputs(&self, function: &Function) -> impl Iterator<Item = &'a Param> + use<'a> {
        let params = &self.index.params;
        let procedure = function.kind == FunctionKind::Procedure;
        function
            .params
            .iter()
            .map(move |id| &params[id])
            .filter(move |param| param.mode != ParamMode::Out || procedure)
    }

    fn same_input_types(&self, a: &Function, b: &Function) -> bool {
        let input_types = |function: &Function| {
            self.inputs(function)
                .filter(|param| param.mode != ParamMode::Out)
                .map(|param| param.ty)
        };
        input_types(a).eq(input_types(b))
    }

    fn same_signature(&self, a: &Function, b: &Function) -> bool {
        self.inputs(a)
            .map(|param| param.ty)
            .eq(self.inputs(b).map(|param| param.ty))
    }

    fn bind(&self, function: &Function, args: &[CallArg]) -> Option<SmallVec<[Option<Ty>; 4]>> {
        self.bind_inputs(function, args)
            .map(|binding| binding.params)
    }

    fn bind_with_defaults(&self, function: &Function, args: &[CallArg]) -> Option<BoundCall> {
        let Binding {
            mut params,
            assigned,
        } = self.bind_inputs(function, args)?;
        let mut bound_args = SmallVec::from_slice(args);
        for (param, assigned) in self.inputs(function).zip(assigned) {
            if !assigned {
                params.push(param.ty);
                bound_args.push(CallArg::positional(
                    param
                        .default_ty
                        .map_or(ArgType::UnknownLiteral, ArgType::Known),
                ));
            }
        }
        Some(BoundCall {
            params,
            args: bound_args,
        })
    }

    pub(crate) fn default_conflict(
        &self,
        function: &Function,
        args: &[CallArg],
    ) -> Option<DefaultConflict> {
        let Binding {
            mut params,
            assigned,
        } = self.bind_inputs(function, args)?;
        let mut solution = self
            .solve(&params, args)
            .filter(|solution| !solution.uncertain)?;
        let mut bound_args = SmallVec::<[CallArg; 4]>::from_slice(args);
        for (position, (param, assigned)) in self.inputs(function).zip(assigned).enumerate() {
            if assigned {
                continue;
            }
            params.push(param.ty);
            bound_args.push(CallArg::positional(
                param
                    .default_ty
                    .map_or(ArgType::UnknownLiteral, ArgType::Known),
            ));
            if let Some(next) = self.solve(&params, &bound_args) {
                if next.uncertain {
                    return None;
                }
                solution = next;
                continue;
            }
            let ty = param.ty?;
            let pseudo = self.pseudo(ty)?;
            let default_ty = param.default_ty?;
            let (resolved, default) = match self.resolve_pseudo(pseudo, &solution) {
                Some(resolved) => (resolved, default_ty),
                None => match pseudo {
                    Pseudo::AnyRange => (solution.element?, self.subtype_of(default_ty)?),
                    Pseudo::AnyMultirange => (
                        solution.element?,
                        self.range_of(default_ty)
                            .and_then(|range| self.subtype_of(range))?,
                    ),
                    Pseudo::AnyArray => (solution.element?, self.index.element_type(default_ty)?),
                    Pseudo::AnyCompatibleRange => {
                        (solution.compatible?, self.subtype_of(default_ty)?)
                    }
                    Pseudo::AnyCompatibleMultirange => (
                        solution.compatible?,
                        self.range_of(default_ty)
                            .and_then(|range| self.subtype_of(range))?,
                    ),
                    Pseudo::AnyCompatibleArray => {
                        (solution.compatible?, self.index.element_type(default_ty)?)
                    }
                    Pseudo::Any
                    | Pseudo::AnyElement
                    | Pseudo::AnyNonArray
                    | Pseudo::AnyEnum
                    | Pseudo::AnyCompatible
                    | Pseudo::AnyCompatibleNonArray
                    | Pseudo::Record => return None,
                },
            };
            return Some(DefaultConflict {
                param: ty,
                resolved,
                default,
                name: param.name,
                position,
            });
        }
        None
    }

    fn bind_inputs(&self, function: &Function, args: &[CallArg]) -> Option<Binding> {
        let inputs: SmallVec<[&Param; 8]> = self.inputs(function).collect();
        let variadic = inputs
            .last()
            .is_some_and(|param| param.mode == ParamMode::Variadic);
        let fixed = inputs.len() - usize::from(variadic);
        let mut assigned: SmallVec<[bool; 8]> = smallvec![false; inputs.len()];
        let mut params = SmallVec::with_capacity(args.len());
        let mut seen_named = false;
        if variadic
            && args.iter().any(|arg| arg.name.is_some())
            && !args.iter().any(|arg| arg.variadic)
        {
            return None;
        }
        for (i, arg) in args.iter().enumerate() {
            let position = match arg.name {
                Some(name) => {
                    seen_named = true;
                    let position = inputs.iter().position(|param| param.name == Some(name))?;
                    if assigned[position] {
                        return None;
                    }
                    position
                }
                None if seen_named => return None,
                None if i < fixed => i,
                None if variadic => fixed,
                None => return None,
            };
            let param = inputs[position];
            if arg.variadic && assigned[position] {
                return None;
            }
            if param.mode == ParamMode::Variadic && arg.name.is_some() && !arg.variadic {
                return None;
            }
            assigned[position] = true;
            let ty = match (param.mode, arg.name, arg.variadic) {
                (ParamMode::Variadic, None, false) => {
                    param.ty.and_then(|ty| self.variadic_element(ty))
                }
                (ParamMode::In | ParamMode::Out | ParamMode::InOut | ParamMode::Variadic, _, _) => {
                    param.ty
                }
            };
            params.push(ty);
        }
        inputs
            .iter()
            .zip(&assigned)
            .all(|(param, assigned)| *assigned || param.has_default)
            .then_some(Binding { params, assigned })
    }

    fn variadic_element(&self, ty: Ty) -> Option<Ty> {
        match self.pseudo(ty) {
            Some(Pseudo::AnyArray) => self.builtin_types.anyelement.map(Ty::Type),
            Some(Pseudo::AnyCompatibleArray) => self.builtin_types.anycompatible.map(Ty::Type),
            Some(
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyNonArray
                | Pseudo::AnyEnum
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange
                | Pseudo::Record,
            )
            | None => Some(self.index.element_type(ty).unwrap_or(ty)),
        }
    }

    fn arg_match(&self, arg: ArgType, param: Option<Ty>) -> Option<Match> {
        let Some(param) = param else {
            return Some(Match::Uncertain);
        };
        match arg {
            ArgType::Known(arg) => self.coerce(arg, param),
            ArgType::UnknownLiteral => (!self.is_internal(param)).then_some(Match::UnknownLiteral),
            ArgType::Untyped => Some(Match::Uncertain),
        }
    }

    pub(crate) fn coercion(&self, source: Ty, target: Ty, context: CastContext) -> Coercion {
        if self.inherits(source, target) {
            return Coercion::Yes;
        }
        match self.coercion_path(source, target, context) {
            CoercionPath::Binary
            | CoercionPath::Function
            | CoercionPath::InOut
            | CoercionPath::Array => Coercion::Yes,
            CoercionPath::Missing => Coercion::No,
            CoercionPath::Unknown => Coercion::Unknown,
        }
    }

    pub(crate) fn rejects_pseudo_value_cast(
        &self,
        source: Ty,
        target: Ty,
        context: CastContext,
    ) -> bool {
        let record = match self.pseudo(source) {
            Some(Pseudo::AnyArray) => false,
            Some(Pseudo::Record) => true,
            Some(
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyNonArray
                | Pseudo::AnyEnum
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleArray
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange,
            )
            | None => return false,
        };
        if source == target {
            return false;
        }
        let Some(target) = self.index.base_type(target) else {
            return false;
        };
        if self.is_pseudo(target) {
            return false;
        }
        if record
            && (self.category(target) == Some(Category::Composite)
                || matches!(target, Ty::Table(_) | Ty::Cte(_)))
        {
            return false;
        }
        match context {
            CastContext::Implicit => true,
            CastContext::Assignment | CastContext::Explicit => {
                self.category(target) != Some(Category::String)
            }
        }
    }

    pub(crate) fn function_style_cast(&self, source: Ty, target: Ty) -> Coercion {
        if self.is_pseudo(source) || self.is_pseudo(target) {
            return Coercion::No;
        }
        match self.coercion_path(source, target, CastContext::Explicit) {
            CoercionPath::Binary => Coercion::Yes,
            CoercionPath::InOut => {
                let composite_to_string = self.category(source) == Some(Category::Composite)
                    && self.category(target) == Some(Category::String);
                if composite_to_string {
                    Coercion::No
                } else {
                    Coercion::Yes
                }
            }
            CoercionPath::Function | CoercionPath::Array | CoercionPath::Missing => Coercion::No,
            CoercionPath::Unknown => Coercion::Unknown,
        }
    }

    pub(crate) fn has_exact_match(
        &self,
        mut candidates: impl Iterator<Item = FunctionId>,
        args: &[CallArg],
    ) -> bool {
        candidates.any(|id| {
            self.bind(&self.index.functions[id], args)
                .is_some_and(|params| {
                    params.len() == args.len()
                        && params.iter().zip(args).all(|(param, arg)| {
                            matches!(arg.ty, ArgType::Known(ty) if *param == Some(ty))
                        })
                })
        })
    }

    fn coercion_path(&self, source: Ty, target: Ty, context: CastContext) -> CoercionPath {
        if source == target {
            return CoercionPath::Binary;
        }
        if self.is_internal(source) || self.is_internal(target) {
            return CoercionPath::Missing;
        }
        if self.pseudo(source).is_some() || self.pseudo(target).is_some() {
            return CoercionPath::Unknown;
        }
        let (Some(source), Some(target)) =
            (self.index.base_type(source), self.index.base_type(target))
        else {
            return CoercionPath::Unknown;
        };
        if source == target {
            return CoercionPath::Binary;
        }
        if let Some(cast) = self
            .index
            .casts
            .get(CastTypes { source, target })
            .find(|cast| !self.dropped_casts.contains(cast))
        {
            let cast = &self.index.casts[cast];
            if cast_rank(cast.context) > cast_rank(context) {
                return CoercionPath::Missing;
            }
            return match cast.method {
                CastMethod::Function => CoercionPath::Function,
                CastMethod::Binary => CoercionPath::Binary,
                CastMethod::InOut => CoercionPath::InOut,
            };
        }
        if context == CastContext::Explicit
            && self.type_kind(source) == Some(TypeKind::Range)
            && self.multirange_of(source) == Some(target)
        {
            return CoercionPath::Function;
        }
        if !self.is_vector(target)
            && let (Some(source_element), Some(target_element)) = (
                self.index.element_type(source),
                self.index.element_type(target),
            )
        {
            match self.coercion_path(source_element, target_element, context) {
                CoercionPath::Binary
                | CoercionPath::Function
                | CoercionPath::InOut
                | CoercionPath::Array => return CoercionPath::Array,
                CoercionPath::Unknown => return CoercionPath::Unknown,
                CoercionPath::Missing => {}
            }
        }
        let (Some(source_category), Some(target_category)) =
            (self.category(source), self.category(target))
        else {
            return CoercionPath::Unknown;
        };
        let in_out = match context {
            CastContext::Implicit => false,
            CastContext::Assignment => target_category == Category::String,
            CastContext::Explicit => {
                target_category == Category::String || source_category == Category::String
            }
        };
        if in_out {
            CoercionPath::InOut
        } else {
            CoercionPath::Missing
        }
    }

    fn inherits(&self, child: Ty, parent: Ty) -> bool {
        let Some(Ty::Table(child)) = self.index.base_type(child) else {
            return false;
        };
        match parent {
            Ty::Table(parent) => self
                .inheritances
                .ancestors(child, |_| true)
                .contains(&parent),
            Ty::Type(parent) => self.index.tables[child].of_type == Some(parent),
            Ty::Cte(_) | Ty::Array(_) => false,
        }
    }

    fn coerce(&self, arg: Ty, param: Ty) -> Option<Match> {
        if self.inherits(arg, param) {
            return Some(Match::Implicit);
        }
        self.coerce_type(arg, param)
    }

    fn coerce_type(&self, arg: Ty, param: Ty) -> Option<Match> {
        if arg == param {
            return Some(Match::Exact);
        }
        if self.is_internal(arg) || self.is_internal(param) {
            return None;
        }
        if self.is_record(arg) {
            return self.coerce_record(param);
        }
        if let Some(pseudo) = self.pseudo(arg) {
            if pseudo == Pseudo::Any && self.pseudo(param).is_none() {
                return None;
            }
            return Some(Match::Uncertain);
        }
        let Some(arg_base) = self.index.base_type(arg) else {
            return Some(Match::Uncertain);
        };
        if let Some(pseudo) = self.pseudo(param) {
            let accepts = match pseudo {
                Pseudo::Any | Pseudo::AnyElement | Pseudo::AnyCompatible => true,
                Pseudo::AnyArray | Pseudo::AnyCompatibleArray => {
                    self.index.element_type(arg_base).is_some()
                }
                Pseudo::AnyNonArray | Pseudo::AnyCompatibleNonArray => {
                    self.index.element_type(arg_base).is_none()
                }
                Pseudo::AnyEnum => self.type_kind(arg) == Some(TypeKind::Enum),
                Pseudo::AnyRange | Pseudo::AnyCompatibleRange => {
                    self.type_kind(arg_base) == Some(TypeKind::Range)
                }
                Pseudo::AnyMultirange | Pseudo::AnyCompatibleMultirange => {
                    self.type_kind(arg_base) == Some(TypeKind::Multirange)
                }
                Pseudo::Record => self.category(arg_base) == Some(Category::Composite),
            };
            return accepts.then_some(Match::Polymorphic);
        }
        let Some(param_base) = self.index.base_type(param) else {
            return Some(Match::Uncertain);
        };
        if arg_base == param_base {
            return Some(if param == param_base {
                Match::DomainBase
            } else {
                Match::Implicit
            });
        }
        if let Some(cast) = self
            .index
            .casts
            .get(CastTypes {
                source: arg_base,
                target: param_base,
            })
            .find(|cast| !self.dropped_casts.contains(cast))
        {
            return (self.index.casts[cast].context == CastContext::Implicit)
                .then_some(Match::Implicit);
        }
        if self.is_vector(param_base) {
            return None;
        }
        let arg_element = self.index.element_type(arg_base)?;
        let param_element = self.index.element_type(param_base)?;
        if self.is_record(arg_element) && !self.is_record(param_element) {
            return None;
        }
        if self.is_record(param_element)
            && self
                .index
                .base_type(arg_element)
                .is_some_and(|base| self.category(base) == Some(Category::Composite))
        {
            return Some(Match::Implicit);
        }
        match self.coerce_type(arg_element, param_element)? {
            Match::Exact | Match::DomainBase | Match::Implicit => Some(Match::Implicit),
            Match::Uncertain => Some(Match::Uncertain),
            Match::Polymorphic | Match::UnknownLiteral => None,
        }
    }

    fn coerce_record(&self, param: Ty) -> Option<Match> {
        match self.pseudo(param) {
            Some(
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyNonArray
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleNonArray,
            ) => Some(Match::Polymorphic),
            Some(Pseudo::Record) => Some(Match::Exact),
            Some(
                Pseudo::AnyEnum
                | Pseudo::AnyArray
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatibleArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange,
            ) => None,
            None => match self.index.base_type(param) {
                Some(base) if self.category(base) != Some(Category::Composite) => None,
                Some(_) | None => Some(Match::Uncertain),
            },
        }
    }

    fn solve(&self, params: &[Option<Ty>], args: &[CallArg]) -> Option<Polymorphic> {
        let mut solution = Polymorphic::default();
        let mut nonarray = false;
        let mut is_enum = false;
        let mut compatible_nonarray = false;
        let mut compatible: SmallVec<[CompatibleType; 4]> = SmallVec::new();
        let mut compatible_range_subtype = None;
        for (arg, param) in args.iter().zip(params) {
            let Some(pseudo) = param
                .and_then(|param| self.pseudo(param))
                .filter(|pseudo| !matches!(pseudo, Pseudo::Any | Pseudo::Record))
            else {
                continue;
            };
            nonarray |= pseudo == Pseudo::AnyNonArray;
            is_enum |= pseudo == Pseudo::AnyEnum;
            compatible_nonarray |= pseudo == Pseudo::AnyCompatibleNonArray;
            solution.has_compatible_range |= matches!(
                pseudo,
                Pseudo::AnyCompatibleRange | Pseudo::AnyCompatibleMultirange
            );
            let actual = match arg.ty {
                ArgType::Known(ty) if self.pseudo(ty).is_none() || self.is_record(ty) => ty,
                ArgType::UnknownLiteral => continue,
                ArgType::Known(_) | ArgType::Untyped => {
                    solution.uncertain = true;
                    continue;
                }
            };
            let Some(base) = self.index.base_type(actual) else {
                solution.uncertain = true;
                continue;
            };
            match pseudo {
                Pseudo::AnyElement | Pseudo::AnyNonArray | Pseudo::AnyEnum => {
                    unify(&mut solution.element, actual)?;
                }
                Pseudo::AnyArray => unify(&mut solution.array, base)?,
                Pseudo::AnyRange => unify(&mut solution.range, base)?,
                Pseudo::AnyMultirange => unify(&mut solution.multirange, base)?,
                Pseudo::AnyCompatible | Pseudo::AnyCompatibleNonArray => {
                    push_compatible(&mut compatible, actual, base);
                }
                Pseudo::AnyCompatibleArray => {
                    let element = self.index.element_type(base)?;
                    let Some(element_base) = self.index.base_type(element) else {
                        solution.uncertain = true;
                        continue;
                    };
                    push_compatible(&mut compatible, element, element_base);
                }
                Pseudo::AnyCompatibleRange => {
                    let first = solution.compatible_range.is_none();
                    unify(&mut solution.compatible_range, base)?;
                    if first {
                        match self.subtype_of(base) {
                            Some(subtype) => {
                                compatible_range_subtype = Some(subtype);
                                match self.index.base_type(subtype) {
                                    Some(subtype_base) => {
                                        push_compatible(&mut compatible, subtype, subtype_base);
                                    }
                                    None => solution.uncertain = true,
                                }
                            }
                            None => solution.uncertain = true,
                        }
                    }
                }
                Pseudo::AnyCompatibleMultirange => {
                    unify(&mut solution.compatible_multirange, base)?;
                }
                Pseudo::Any | Pseudo::Record => {}
            }
        }
        if let Some(multirange) = solution.multirange {
            match self.range_of(multirange) {
                Some(range) => unify(&mut solution.range, range)?,
                None => solution.uncertain = true,
            }
        }
        if let Some(array) = solution.array {
            unify(&mut solution.element, self.index.element_type(array)?)?;
        }
        if let Some(range) = solution.range {
            match self.subtype_of(range) {
                Some(subtype) => unify(&mut solution.element, subtype)?,
                None => solution.uncertain = true,
            }
        }
        if let Some(element) = solution.element {
            if nonarray && self.is_array(element) {
                return None;
            }
            if is_enum && !self.is_enum(element) {
                return None;
            }
        } else if is_enum && !solution.uncertain {
            return None;
        }
        if let Some(multirange) = solution.compatible_multirange {
            match self.range_of(multirange) {
                Some(range) => {
                    let first = solution.compatible_range.is_none();
                    unify(&mut solution.compatible_range, range)?;
                    if first {
                        match self.subtype_of(range) {
                            Some(subtype) => {
                                compatible_range_subtype = Some(subtype);
                                match self.index.base_type(subtype) {
                                    Some(subtype_base) => {
                                        push_compatible(&mut compatible, subtype, subtype_base);
                                    }
                                    None => solution.uncertain = true,
                                }
                            }
                            None => solution.uncertain = true,
                        }
                    }
                }
                None => solution.uncertain = true,
            }
        }
        let target = if compatible.is_empty() {
            None
        } else {
            Some(self.common_type(&compatible)?)
        };
        if let Some(target) = target {
            for compatible in &compatible {
                match self.coerce(compatible.actual, target)? {
                    Match::Exact | Match::DomainBase | Match::Implicit => {}
                    Match::Uncertain => solution.uncertain = true,
                    Match::Polymorphic | Match::UnknownLiteral => return None,
                }
            }
            if compatible_range_subtype.is_some_and(|subtype| target != subtype) {
                return None;
            }
            if compatible_nonarray && self.is_array(target) {
                return None;
            }
        }
        solution.compatible = target;
        Some(solution)
    }

    pub(crate) fn find_common_type(&self, left: Ty, right: Ty) -> Option<Ty> {
        let left = CompatibleType {
            actual: left,
            base: self.index.base_type(left)?,
        };
        let right = CompatibleType {
            actual: right,
            base: self.index.base_type(right)?,
        };
        self.common_type(&[left, right])
    }

    pub(crate) fn resolve_common_type(&self, left: Ty, right: Ty) -> CommonTypeResult {
        match self.common_type_step(left, right) {
            CommonTypeResult::Found(ty)
                if self.coerce(left, ty).is_none() || self.coerce(right, ty).is_none() =>
            {
                CommonTypeResult::Mismatch
            }
            result => result,
        }
    }

    fn common_type_step(&self, left: Ty, right: Ty) -> CommonTypeResult {
        if left == right {
            return CommonTypeResult::Found(left);
        }
        let (Some(left_base), Some(right_base)) =
            (self.index.base_type(left), self.index.base_type(right))
        else {
            return CommonTypeResult::Unknown;
        };
        match (self.is_record(left_base), self.is_record(right_base)) {
            (true, false) if self.is_concrete(right_base) => return CommonTypeResult::Mismatch,
            (false, true) if self.is_concrete(left_base) => return CommonTypeResult::Mismatch,
            (true, _) | (_, true) | (false, false) => {}
        }
        if self.is_pseudo(left_base) || self.is_pseudo(right_base) {
            let anyarray_value = |pseudo: Ty, other: Ty| {
                self.pseudo(pseudo) == Some(Pseudo::AnyArray) && self.is_concrete(other)
            };
            if !self.polymorphic_body
                && (anyarray_value(left_base, right_base) || anyarray_value(right_base, left_base))
            {
                return CommonTypeResult::Mismatch;
            }
            return CommonTypeResult::Unknown;
        }
        if let (Some(left_category), Some(right_category)) =
            (self.category(left_base), self.category(right_base))
            && left_category != right_category
        {
            return CommonTypeResult::Mismatch;
        }
        match self.find_common_type(left, right) {
            Some(ty) => CommonTypeResult::Found(ty),
            None => CommonTypeResult::Unknown,
        }
    }

    fn common_type(&self, types: &[CompatibleType]) -> Option<Ty> {
        let first = *types.first()?;
        if types.iter().all(|ty| ty.actual == first.actual) {
            return Some(first.actual);
        }
        let mut common = first.base;
        let mut category = self.category(common);
        let mut preferred = self.is_preferred(common);
        for &CompatibleType { base, .. } in &types[1..] {
            if base == common {
                continue;
            }
            let base_category = self.category(base);
            if base_category != category {
                return None;
            }
            if !preferred
                && self.coerces_implicitly(common, base)
                && !self.coerces_implicitly(base, common)
            {
                common = base;
                category = base_category;
                preferred = self.is_preferred(base);
            }
        }
        Some(common)
    }

    fn coerces_implicitly(&self, from: Ty, to: Ty) -> bool {
        matches!(
            self.coerce(from, to),
            Some(Match::Exact | Match::DomainBase | Match::Implicit)
        )
    }

    fn is_domain(&self, ty: Ty) -> bool {
        self.index.base_type(ty).is_some_and(|base| base != ty)
    }

    fn is_array(&self, ty: Ty) -> bool {
        self.index
            .base_type(ty)
            .is_some_and(|base| self.index.element_type(base).is_some())
    }

    fn is_enum(&self, ty: Ty) -> bool {
        self.type_kind(ty) == Some(TypeKind::Enum)
    }

    fn multirange_of(&self, range: Ty) -> Option<Ty> {
        let Ty::Type(range) = range else {
            return None;
        };
        self.index
            .types
            .with_range(range)
            .find(|id| self.index.types[*id].kind == TypeKind::Multirange)
            .map(Ty::Type)
    }

    fn subtype_of(&self, range: Ty) -> Option<Ty> {
        match range {
            Ty::Type(id) => self.index.types[id].subtype,
            Ty::Table(_) | Ty::Cte(_) | Ty::Array(_) => None,
        }
    }

    fn range_of(&self, multirange: Ty) -> Option<Ty> {
        match multirange {
            Ty::Type(id) => self.index.types[id].range.map(Ty::Type),
            Ty::Table(_) | Ty::Cte(_) | Ty::Array(_) => None,
        }
    }

    fn resolve_unknown_literals<Id>(&self, viable: &mut Viable<Id>, args: &[CallArg]) {
        if viable.len() < 2 {
            return;
        }
        let mut slots: SmallVec<[UnknownSlot; 4]> = SmallVec::new();
        for (position, _) in args
            .iter()
            .enumerate()
            .filter(|(_, arg)| arg.ty == ArgType::UnknownLiteral)
        {
            let category_at = |candidate: &Candidate<Id>| {
                candidate.params[position].and_then(|param| self.category(param))
            };
            let mut categories = viable.iter().map(category_at);
            let first = categories.next().flatten();
            let category = if viable
                .iter()
                .any(|candidate| category_at(candidate) == Some(Category::String))
            {
                Category::String
            } else if let Some(first) = first
                && categories.all(|category| category == Some(first))
            {
                first
            } else {
                return;
            };
            let has_preferred = viable.iter().any(|candidate| {
                category_at(candidate) == Some(category)
                    && candidate.params[position].is_some_and(|param| self.is_preferred(param))
            });
            slots.push(UnknownSlot {
                position,
                category,
                has_preferred,
            });
        }
        if slots.is_empty() {
            return;
        }
        let matches = |candidate: &Candidate<Id>| {
            slots
                .iter()
                .all(|slot| self.matches_unknown_slot(candidate, *slot))
        };
        if viable.iter().any(matches) {
            viable.retain(|candidate| matches(candidate));
        }
    }

    fn matches_unknown_slot<Id>(&self, candidate: &Candidate<Id>, slot: UnknownSlot) -> bool {
        let Some(param) = candidate.params[slot.position] else {
            return false;
        };
        if self.category(param) != Some(slot.category) {
            return false;
        }
        !slot.has_preferred || self.is_preferred(param)
    }

    fn assume_known_type<Id>(&self, viable: &mut Viable<Id>, args: &[CallArg]) {
        if viable.len() < 2 || !args.iter().any(|arg| arg.ty == ArgType::UnknownLiteral) {
            return;
        }
        let mut known = None;
        for arg in args {
            let ty = match arg.ty {
                ArgType::UnknownLiteral => continue,
                ArgType::Untyped => return,
                ArgType::Known(ty) => ty,
            };
            let Some(base) = self.index.base_type(ty) else {
                return;
            };
            if known.is_some_and(|known| known != base) {
                return;
            }
            known = Some(base);
        }
        let Some(known) = known else {
            return;
        };
        let assumed: SmallVec<[CallArg; 4]> = args
            .iter()
            .map(|arg| CallArg {
                ty: ArgType::Known(known),
                ..*arg
            })
            .collect();
        let mut coercible = viable.iter().enumerate().filter(|(_, candidate)| {
            assumed
                .iter()
                .zip(&candidate.params)
                .all(|(arg, param)| self.arg_match(arg.ty, *param).is_some())
                && self.solve(&candidate.params, &assumed).is_some()
        });
        if let (Some((index, _)), None) = (coercible.next(), coercible.next()) {
            viable.swap(0, index);
            viable.truncate(1);
        }
    }

    fn base_type_kind(&self, ty: Ty) -> Option<TypeKind> {
        self.index
            .base_type(ty)
            .and_then(|base| self.type_kind(base))
    }

    fn type_kind(&self, ty: Ty) -> Option<TypeKind> {
        match ty {
            Ty::Type(id) => Some(self.index.types[id].kind),
            Ty::Table(_) | Ty::Cte(_) | Ty::Array(_) => None,
        }
    }

    pub(crate) fn rejects_type_modifier(&self, ty: Ty) -> bool {
        match ty {
            Ty::Table(_) | Ty::Cte(_) => true,
            Ty::Array(_) => false,
            Ty::Type(id) => {
                let def = &self.index.types[id];
                def.kind != TypeKind::Shell && !def.accepts_modifier
            }
        }
    }

    fn builtin_name(&self, ty: Ty) -> Option<&'a str> {
        let Ty::Type(id) = ty else {
            return None;
        };
        let ty = &self.index.types[id];
        (ty.schema == self.pg_catalog).then(|| self.index.names.resolve(ty.name))
    }

    fn pseudo(&self, ty: Ty) -> Option<Pseudo> {
        let Ty::Type(id) = ty else {
            return None;
        };
        if self.index.types[id].category != Some(Category::Pseudo) {
            return None;
        }
        Some(match self.builtin_name(ty)? {
            "any" => Pseudo::Any,
            "anyelement" => Pseudo::AnyElement,
            "anyarray" => Pseudo::AnyArray,
            "anynonarray" => Pseudo::AnyNonArray,
            "anyenum" => Pseudo::AnyEnum,
            "anyrange" => Pseudo::AnyRange,
            "anymultirange" => Pseudo::AnyMultirange,
            "anycompatible" => Pseudo::AnyCompatible,
            "anycompatiblearray" => Pseudo::AnyCompatibleArray,
            "anycompatiblenonarray" => Pseudo::AnyCompatibleNonArray,
            "anycompatiblerange" => Pseudo::AnyCompatibleRange,
            "anycompatiblemultirange" => Pseudo::AnyCompatibleMultirange,
            "record" => Pseudo::Record,
            _ => return None,
        })
    }

    pub(crate) fn pseudo_input(&self, ty: Ty) -> PseudoInput {
        if let Some(pseudo) = self.pseudo(ty) {
            return match pseudo {
                Pseudo::AnyArray
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatibleArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange => PseudoInput::RejectsLiterals,
                Pseudo::AnyEnum => PseudoInput::NoUnknownCast,
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyNonArray
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::Record => PseudoInput::Accepted,
            };
        }
        let Ty::Type(id) = ty else {
            return PseudoInput::Accepted;
        };
        if self.index.types[id].category != Some(Category::Pseudo) {
            return PseudoInput::Accepted;
        }
        match self.builtin_name(ty) {
            Some(
                "trigger" | "event_trigger" | "language_handler" | "fdw_handler"
                | "index_am_handler" | "tsm_handler" | "table_am_handler",
            ) => PseudoInput::RejectsAll,
            Some("pg_ddl_command") => PseudoInput::RejectsLiterals,
            Some("internal") => PseudoInput::NoUnknownCast,
            _ => PseudoInput::Accepted,
        }
    }

    pub(crate) fn rejects_polymorphic_cast(&self, source: Ty, target: Ty) -> bool {
        let Some(pseudo) = self.pseudo(target) else {
            return false;
        };
        if self.pseudo(source).is_some() {
            return false;
        }
        match pseudo {
            Pseudo::AnyArray | Pseudo::AnyCompatibleArray => !self.is_array(source),
            Pseudo::AnyNonArray | Pseudo::AnyCompatibleNonArray => self.is_array(source),
            Pseudo::AnyEnum => !self.is_enum(source),
            Pseudo::AnyRange | Pseudo::AnyCompatibleRange => self
                .base_type_kind(source)
                .is_some_and(|kind| kind != TypeKind::Range),
            Pseudo::AnyMultirange | Pseudo::AnyCompatibleMultirange => self
                .base_type_kind(source)
                .is_some_and(|kind| kind != TypeKind::Multirange),
            Pseudo::Any | Pseudo::AnyElement | Pseudo::AnyCompatible | Pseudo::Record => false,
        }
    }

    pub(crate) fn is_vector(&self, ty: Ty) -> bool {
        matches!(self.builtin_name(ty), Some("int2vector" | "oidvector"))
    }

    fn is_internal(&self, ty: Ty) -> bool {
        self.builtin_name(ty) == Some("internal")
    }

    pub(crate) fn is_binary_coercible(&self, source: Ty, target: Ty) -> bool {
        if source == target {
            return true;
        }
        if self.is_internal(source) || self.is_internal(target) {
            return false;
        }
        let Some(source) = self.index.base_type(source) else {
            return false;
        };
        if source == target {
            return true;
        }
        if self.pseudo(target).is_some() {
            return self.coerce(source, target) == Some(Match::Polymorphic);
        }
        if self
            .index
            .element_type(target)
            .is_some_and(|element| self.is_record(element))
            && self.index.element_type(source).is_some_and(|element| {
                self.index
                    .base_type(element)
                    .is_some_and(|base| self.category(base) == Some(Category::Composite))
            })
        {
            return true;
        }
        self.index
            .casts
            .get(CastTypes { source, target })
            .find(|cast| !self.dropped_casts.contains(cast))
            .is_some_and(|cast| {
                let cast = &self.index.casts[cast];
                cast.context == CastContext::Implicit && cast.method == CastMethod::Binary
            })
    }

    pub(crate) fn record_coercion(&self, target: Ty) -> Coercion {
        if self.is_pseudo(target) {
            return Coercion::Unknown;
        }
        match self.category(target) {
            Some(Category::String) => Coercion::Yes,
            Some(Category::Composite) | None => Coercion::Unknown,
            Some(_) => Coercion::No,
        }
    }

    pub(crate) fn is_pseudo(&self, ty: Ty) -> bool {
        self.pseudo(ty).is_some()
    }

    fn is_concrete(&self, ty: Ty) -> bool {
        self.category(ty)
            .is_some_and(|category| category != Category::Pseudo)
    }

    pub(crate) fn is_polymorphic(&self, ty: Ty) -> bool {
        match self.pseudo(ty) {
            Some(
                Pseudo::Any
                | Pseudo::AnyElement
                | Pseudo::AnyArray
                | Pseudo::AnyNonArray
                | Pseudo::AnyEnum
                | Pseudo::AnyRange
                | Pseudo::AnyMultirange
                | Pseudo::AnyCompatible
                | Pseudo::AnyCompatibleArray
                | Pseudo::AnyCompatibleNonArray
                | Pseudo::AnyCompatibleRange
                | Pseudo::AnyCompatibleMultirange,
            ) => true,
            Some(Pseudo::Record) | None => false,
        }
    }

    pub(crate) fn polymorphic_array_name(&self, element: Ty) -> Option<&'static str> {
        match self.pseudo(element)? {
            Pseudo::AnyElement | Pseudo::AnyNonArray | Pseudo::AnyEnum => Some("anyarray"),
            Pseudo::AnyCompatible | Pseudo::AnyCompatibleNonArray => Some("anycompatiblearray"),
            Pseudo::Any
            | Pseudo::AnyArray
            | Pseudo::AnyRange
            | Pseudo::AnyMultirange
            | Pseudo::AnyCompatibleArray
            | Pseudo::AnyCompatibleRange
            | Pseudo::AnyCompatibleMultirange
            | Pseudo::Record => None,
        }
    }

    pub(crate) fn is_any(&self, ty: Ty) -> bool {
        matches!(self.pseudo(ty), Some(Pseudo::Any))
    }

    pub(crate) fn is_any_array(&self, ty: Ty) -> bool {
        matches!(self.pseudo(ty), Some(Pseudo::AnyArray))
    }

    pub(crate) fn is_any_enum(&self, ty: Ty) -> bool {
        matches!(self.pseudo(ty), Some(Pseudo::AnyEnum))
    }

    pub(crate) fn is_any_range(&self, ty: Ty) -> bool {
        matches!(self.pseudo(ty), Some(Pseudo::AnyRange))
    }

    pub(crate) fn is_any_multirange(&self, ty: Ty) -> bool {
        matches!(self.pseudo(ty), Some(Pseudo::AnyMultirange))
    }

    pub(crate) fn is_preferred_in_category(&self, ty: Ty, category_of: Ty) -> bool {
        self.is_preferred(ty) && self.category(ty) == self.category(category_of)
    }

    pub(crate) fn rejects_arg(&self, arg: ArgType, param: Ty) -> bool {
        self.arg_match(arg, Some(param)).is_none()
    }

    pub(crate) fn is_string(&self, ty: ArgType) -> bool {
        match ty {
            ArgType::Known(ty) => self.category(ty) == Some(Category::String),
            ArgType::UnknownLiteral => true,
            ArgType::Untyped => false,
        }
    }

    fn category(&self, ty: Ty) -> Option<Category> {
        let id = match ty {
            Ty::Array(_) => return Some(Category::Array),
            Ty::Table(_) | Ty::Cte(_) => return Some(Category::Composite),
            Ty::Type(id) => id,
        };
        let ty = &self.index.types[id];
        if let Some(category) = ty.category {
            return Some(category);
        }
        match ty.kind {
            TypeKind::Shell => Some(Category::Pseudo),
            TypeKind::Enum => Some(Category::Enum),
            TypeKind::Range | TypeKind::Multirange => Some(Category::Range),
            TypeKind::Domain => ty.base.and_then(|base| self.category(base)),
            TypeKind::Type if ty.columns.is_some() => Some(Category::Composite),
            TypeKind::Type => Some(Category::User),
        }
    }

    fn is_preferred(&self, ty: Ty) -> bool {
        matches!(ty, Ty::Type(id) if self.index.types[id].preferred)
    }
}

fn retain_max<Id>(viable: &mut Viable<Id>, score: impl Fn(&Candidate<Id>) -> usize) {
    if viable.len() < 2 {
        return;
    }
    let Some(max) = viable.iter().map(&score).max() else {
        return;
    };
    viable.retain(|candidate| score(candidate) == max);
}

fn array_of(element: Ty) -> Option<Ty> {
    match element {
        Ty::Type(_) | Ty::Table(_) | Ty::Cte(_) => Some(element.array()),
        Ty::Array(_) => None,
    }
}

fn unify(slot: &mut Option<Ty>, ty: Ty) -> Option<()> {
    match *slot {
        Some(existing) if existing != ty => None,
        Some(_) | None => {
            *slot = Some(ty);
            Some(())
        }
    }
}

#[derive(Clone, Copy)]
struct UnknownSlot {
    position: usize,
    category: Category,
    has_preferred: bool,
}

#[derive(Clone, Copy)]
struct CompatibleType {
    actual: Ty,
    base: Ty,
}

fn push_compatible(types: &mut SmallVec<[CompatibleType; 4]>, actual: Ty, base: Ty) {
    if !types.iter().any(|ty| ty.actual == actual) {
        types.push(CompatibleType { actual, base });
    }
}
