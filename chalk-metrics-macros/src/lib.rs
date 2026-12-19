use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Error, Ident, LitStr, Path, Result, Token, Visibility, braced, bracketed, parenthesized,
    parse_macro_input,
};

mod kw {
    syn::custom_keyword!(group);
    syn::custom_keyword!(namespace);
    syn::custom_keyword!(parent);
    syn::custom_keyword!(tags);
    syn::custom_keyword!(optional);
}

#[proc_macro]
pub fn define_tags(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as TagsInput);
    expand_tags(input, false).into()
}

#[doc(hidden)]
#[proc_macro]
pub fn define_tags_python(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as TagsInput);
    expand_tags(input, true).into()
}

#[proc_macro]
pub fn define_namespaces(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as NamespacesInput);
    expand_namespaces(input).into()
}

#[proc_macro]
pub fn define_metrics(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as MetricsInput);
    match expand_metrics(input, false) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro]
pub fn define_tag_py_bindings(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as TagPyBindingsInput);
    expand_tag_py_bindings(input).into()
}

#[proc_macro]
pub fn define_metric_py_bindings(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as MetricPyBindingsInput);
    match expand_metric_py_bindings(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[doc(hidden)]
#[proc_macro]
pub fn define_metrics_python(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as MetricsInput);
    match expand_metrics(input, true) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

struct TagsInput {
    tags: Vec<TagDef>,
}

struct TagDef {
    vis: Visibility,
    ident: Ident,
    export_name: LitStr,
    values: Option<Vec<(Ident, LitStr)>>,
}

impl Parse for TagsInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut tags = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let ident: Ident = input.parse()?;
            input.parse::<Token![=>]>()?;
            let export_name: LitStr = input.parse()?;

            let values = if input.peek(syn::token::Brace) {
                let content;
                braced!(content in input);
                let mut values = Vec::new();
                while !content.is_empty() {
                    let variant: Ident = content.parse()?;
                    content.parse::<Token![=>]>()?;
                    let value: LitStr = content.parse()?;
                    if content.peek(Token![,]) {
                        content.parse::<Token![,]>()?;
                    }
                    values.push((variant, value));
                }
                Some(values)
            } else {
                input.parse::<Token![;]>()?;
                None
            };

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }

            tags.push(TagDef {
                vis,
                ident,
                export_name,
                values,
            });
        }
        Ok(Self { tags })
    }
}

fn expand_tags(input: TagsInput, python_bindings: bool) -> TokenStream2 {
    let tags = input.tags.into_iter().map(|tag| {
        let vis = tag.vis;
        let ident = tag.ident;
        let export_name = tag.export_name;

        if let Some(values) = tag.values {
            let python_class = if python_bindings {
                quote! { #[::pyo3::pyclass(frozen, eq, eq_int, hash, from_py_object)] }
            } else {
                quote! {}
            };
            let variants = values.iter().map(|(variant, _)| variant);
            let match_arms = values.iter().map(|(variant, value)| {
                quote! { Self::#variant => #value, }
            });

            quote! {
                #python_class
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                #vis enum #ident {
                    #( #variants, )*
                }

                impl #ident {
                    pub const EXPORT_NAME: &'static str = #export_name;

                    pub fn as_str(&self) -> &'static str {
                        match self {
                            #( #match_arms )*
                        }
                    }
                }

                impl ::std::fmt::Display for #ident {
                    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        f.write_str(self.as_str())
                    }
                }

                impl chalk_metrics::__private::MetricTag for #ident {
                    const EXPORT_NAME: &'static str = #export_name;
                    type Ref<'a> = Self;

                    #[inline]
                    fn tag_ref(&self) -> Self {
                        *self
                    }
                }

                impl chalk_metrics::__private::TagRef for #ident {
                    fn export_value(&self) -> ::std::borrow::Cow<'static, str> {
                        ::std::borrow::Cow::Borrowed(self.as_str())
                    }

                    fn value_str(&self) -> &str {
                        self.as_str()
                    }
                }
            }
        } else {
            let python_class = if python_bindings {
                quote! { #[::pyo3::pyclass(frozen, eq, hash, from_py_object)] }
            } else {
                quote! {}
            };
            let python_methods = if python_bindings {
                quote! {
                    #[::pyo3::pymethods]
                    impl #ident {
                        #[new]
                        fn new(value: String) -> Self {
                            Self(value)
                        }

                        #[getter]
                        fn value(&self) -> String {
                            self.0.clone()
                        }
                    }
                }
            } else {
                quote! {}
            };
            quote! {
                #python_class
                #[derive(Debug, Clone, PartialEq, Eq, Hash)]
                #vis struct #ident(pub String);

                impl #ident {
                    pub const EXPORT_NAME: &'static str = #export_name;

                    pub fn as_str(&self) -> &str {
                        &self.0
                    }
                }

                impl ::std::fmt::Display for #ident {
                    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        f.write_str(&self.0)
                    }
                }

                impl From<&str> for #ident {
                    fn from(s: &str) -> Self {
                        Self(s.to_owned())
                    }
                }

                impl From<String> for #ident {
                    fn from(s: String) -> Self {
                        Self(s)
                    }
                }

                #python_methods

                impl chalk_metrics::__private::MetricTag for #ident {
                    const EXPORT_NAME: &'static str = #export_name;
                    type Ref<'a> = &'a str;

                    #[inline]
                    fn tag_ref(&self) -> &str {
                        &self.0
                    }
                }
            }
        }
    });

    quote! { #( #tags )* }
}

struct NamespacesInput {
    namespaces: Vec<NamespaceDef>,
}

struct NamespaceDef {
    vis: Visibility,
    ident: Ident,
    parent: Option<Path>,
    segment: LitStr,
}

impl Parse for NamespacesInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut namespaces = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let ident: Ident = input.parse()?;

            let parent = if input.peek(syn::token::Paren) {
                let content;
                parenthesized!(content in input);
                content.parse::<kw::parent>()?;
                content.parse::<Token![=]>()?;
                Some(content.parse()?)
            } else {
                None
            };

            input.parse::<Token![=>]>()?;
            let segment: LitStr = input.parse()?;
            input.parse::<Token![;]>()?;

            namespaces.push(NamespaceDef {
                vis,
                ident,
                parent,
                segment,
            });
        }
        Ok(Self { namespaces })
    }
}

fn expand_namespaces(input: NamespacesInput) -> TokenStream2 {
    let namespaces = input.namespaces.into_iter().map(|ns| {
        let vis = ns.vis;
        let ident = ns.ident;
        let segment = ns.segment;

        if let Some(parent) = ns.parent {
            quote! {
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                #vis struct #ident;

                impl chalk_metrics::__private::MetricNamespace for #ident {
                    fn path() -> &'static [&'static str] {
                        static PATH: ::std::sync::OnceLock<Box<[&'static str]>> =
                            ::std::sync::OnceLock::new();
                        PATH.get_or_init(|| {
                            let mut segments = <#parent as chalk_metrics::__private::MetricNamespace>::path().to_vec();
                            segments.push(#segment);
                            segments.into_boxed_slice()
                        })
                    }
                }
            }
        } else {
            quote! {
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                #vis struct #ident;

                impl chalk_metrics::__private::MetricNamespace for #ident {
                    #[inline]
                    fn path() -> &'static [&'static str] {
                        &[#segment]
                    }
                }
            }
        }
    });

    quote! { #( #namespaces )* }
}

struct MetricsInput {
    groups: Vec<MetricGroup>,
}

struct MetricGroup {
    namespace: Option<Path>,
    tags: Vec<TagSpec>,
    metrics: Vec<MetricDef>,
}

struct MetricDef {
    vis: Visibility,
    kind: MetricKind,
    ident: Ident,
    name: LitStr,
    description: LitStr,
    extra_tags: Vec<TagSpec>,
}

#[derive(Clone, Copy)]
enum MetricKind {
    Count,
    Gauge,
    Histogram,
}

#[derive(Clone)]
struct TagSpec {
    optional: bool,
    ty: Path,
    alias: Option<Ident>,
}

struct TagPyBindingsInput {
    tags: Vec<TagPyBindingDef>,
}

struct TagPyBindingDef {
    vis: Visibility,
    ident: Ident,
    rust_ty: Path,
}

struct MetricPyBindingsInput {
    metrics: Vec<MetricPyBindingDef>,
}

struct MetricPyBindingDef {
    vis: Visibility,
    kind: MetricKind,
    ident: Ident,
    rust_ty: Path,
    tags: Vec<MetricPyBindingTag>,
}

struct MetricPyBindingTag {
    field: Ident,
    py_ty: Path,
    rust_ty: Path,
}

impl Parse for MetricsInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut groups = Vec::new();
        while !input.is_empty() {
            input.parse::<kw::group>()?;

            let args;
            parenthesized!(args in input);
            let mut namespace = None;
            let mut tags = None;
            while !args.is_empty() {
                if args.peek(kw::namespace) {
                    args.parse::<kw::namespace>()?;
                    args.parse::<Token![=]>()?;
                    namespace = Some(args.parse()?);
                } else if args.peek(kw::tags) {
                    args.parse::<kw::tags>()?;
                    args.parse::<Token![=]>()?;
                    tags = Some(parse_tag_list(&args)?);
                } else {
                    return Err(args.error("expected `namespace = ...` or `tags = [...]`"));
                }

                if args.peek(Token![,]) {
                    args.parse::<Token![,]>()?;
                }
            }

            let content;
            braced!(content in input);
            let mut metrics = Vec::new();
            while !content.is_empty() {
                let vis: Visibility = content.parse()?;
                let kind_ident: Ident = content.parse()?;
                let kind = parse_metric_kind(&kind_ident)?;
                let ident: Ident = content.parse()?;
                content.parse::<Token![=>]>()?;
                let name: LitStr = content.parse()?;
                content.parse::<Token![,]>()?;
                let description: LitStr = content.parse()?;

                let mut extra_tags = Vec::new();
                if content.peek(Token![,]) {
                    content.parse::<Token![,]>()?;
                    if content.peek(kw::tags) {
                        content.parse::<kw::tags>()?;
                        content.parse::<Token![+=]>()?;
                        extra_tags = parse_tag_list(&content)?;
                    }
                }

                content.parse::<Token![;]>()?;

                metrics.push(MetricDef {
                    vis,
                    kind,
                    ident,
                    name,
                    description,
                    extra_tags,
                });
            }

            groups.push(MetricGroup {
                namespace,
                tags: tags.unwrap_or_default(),
                metrics,
            });
        }
        Ok(Self { groups })
    }
}

fn parse_metric_kind(ident: &Ident) -> Result<MetricKind> {
    match ident.to_string().as_str() {
        "count" => Ok(MetricKind::Count),
        "gauge" => Ok(MetricKind::Gauge),
        "histogram" => Ok(MetricKind::Histogram),
        _ => Err(Error::new(
            ident.span(),
            "expected metric type `count`, `gauge`, or `histogram`",
        )),
    }
}

fn parse_tag_list(input: ParseStream<'_>) -> Result<Vec<TagSpec>> {
    let content;
    bracketed!(content in input);
    let refs = Punctuated::<TagSpec, Token![,]>::parse_terminated(&content)?;
    Ok(refs.into_iter().collect())
}

impl Parse for TagSpec {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let optional = if input.peek(kw::optional) {
            input.parse::<kw::optional>()?;
            true
        } else {
            false
        };
        let ty: Path = input.parse()?;
        let alias = if input.peek(Token![as]) {
            input.parse::<Token![as]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(Self {
            optional,
            ty,
            alias,
        })
    }
}

impl Parse for TagPyBindingsInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut tags = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let ident: Ident = input.parse()?;
            input.parse::<Token![=>]>()?;
            let rust_ty: Path = input.parse()?;
            input.parse::<Token![;]>()?;

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }

            tags.push(TagPyBindingDef {
                vis,
                ident,
                rust_ty,
            });
        }
        Ok(Self { tags })
    }
}

impl Parse for MetricPyBindingsInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut metrics = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let kind_ident: Ident = input.parse()?;
            let kind = parse_metric_kind(&kind_ident)?;
            let ident: Ident = input.parse()?;
            input.parse::<Token![=>]>()?;
            let rust_ty: Path = input.parse()?;

            let content;
            braced!(content in input);
            let tags = Punctuated::<MetricPyBindingTag, Token![,]>::parse_terminated(&content)?
                .into_iter()
                .collect();

            if input.peek(Token![;]) {
                input.parse::<Token![;]>()?;
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }

            metrics.push(MetricPyBindingDef {
                vis,
                kind,
                ident,
                rust_ty,
                tags,
            });
        }
        Ok(Self { metrics })
    }
}

impl Parse for MetricPyBindingTag {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let field: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let py_ty: Path = input.parse()?;
        input.parse::<Token![=>]>()?;
        let rust_ty: Path = input.parse()?;
        Ok(Self {
            field,
            py_ty,
            rust_ty,
        })
    }
}

fn expand_tag_py_bindings(input: TagPyBindingsInput) -> TokenStream2 {
    let tags = input.tags.into_iter().map(|tag| {
        let vis = tag.vis;
        let ident = tag.ident;
        let rust_ty = tag.rust_ty;

        quote! {
            #[::pyo3::pyclass(frozen, eq, hash)]
            #[derive(Debug, Clone, PartialEq, Eq, Hash)]
            #vis struct #ident {
                value: String,
            }

            #[::pyo3::pymethods]
            impl #ident {
                #[new]
                fn new(value: String) -> Self {
                    Self { value }
                }

                #[getter]
                fn value(&self) -> String {
                    self.value.clone()
                }
            }

            impl #ident {
                pub fn as_str(&self) -> &str {
                    &self.value
                }

                pub fn into_value(self) -> String {
                    self.value
                }

                pub fn into_rust(self) -> #rust_ty {
                    ::std::convert::From::from(self.value)
                }
            }
        }
    });

    quote! { #( #tags )* }
}

fn expand_metric_py_bindings(input: MetricPyBindingsInput) -> Result<TokenStream2> {
    let metrics = input
        .metrics
        .into_iter()
        .map(expand_metric_py_binding)
        .collect::<Result<Vec<_>>>()?;

    Ok(quote! { #( #metrics )* })
}

fn expand_metric_py_binding(metric: MetricPyBindingDef) -> Result<TokenStream2> {
    let vis = metric.vis;
    let ident = metric.ident;
    let rust_ty = metric.rust_ty;

    let constructor_args = metric.tags.iter().map(|tag| {
        let field = &tag.field;
        let py_ty = &tag.py_ty;
        quote! { #field: #py_ty }
    });
    let constructor_fields = metric.tags.iter().map(|tag| {
        let field = &tag.field;
        let rust_tag_ty = &tag.rust_ty;
        quote! {
            #field: <#rust_tag_ty as ::std::convert::From<String>>::from(#field.into_value()),
        }
    });

    let record_methods = match metric.kind {
        MetricKind::Count => quote! {
            fn record(&self) {
                self.inner.record();
            }

            fn record_value(&self, value: i64) {
                self.inner.record_value(value);
            }
        },
        MetricKind::Gauge | MetricKind::Histogram => quote! {
            fn record(&self, value: f64) {
                self.inner.record(value);
            }
        },
    };

    Ok(quote! {
        #[::pyo3::pyclass(frozen)]
        #vis struct #ident {
            inner: #rust_ty,
        }

        #[::pyo3::pymethods]
        impl #ident {
            #[new]
            fn new(#( #constructor_args ),*) -> Self {
                Self {
                    inner: #rust_ty {
                        #( #constructor_fields )*
                    },
                }
            }

            #record_methods
        }

        impl #ident {
            pub fn inner(&self) -> &#rust_ty {
                &self.inner
            }
        }
    })
}

fn expand_metrics(input: MetricsInput, python_bindings: bool) -> Result<TokenStream2> {
    let mut out = Vec::new();
    for group in input.groups {
        let namespace = group
            .namespace
            .unwrap_or_else(|| syn::parse_quote!(chalk_metrics::__private::NoNamespace));

        for metric in group.metrics {
            let mut tags = group.tags.clone();
            tags.extend(metric.extra_tags.clone());
            out.push(expand_metric(metric, &namespace, &tags, python_bindings)?);
        }
    }
    Ok(quote! { #( #out )* })
}

fn expand_metric(
    metric: MetricDef,
    namespace: &Path,
    tags: &[TagSpec],
    python_bindings: bool,
) -> Result<TokenStream2> {
    let vis = metric.vis;
    let ident = metric.ident;
    let py_ident = format_ident!("Py{}", ident);
    let py_name = LitStr::new(&ident.to_string(), ident.span());
    let name = metric.name;
    let description = metric.description;
    let metric_type = match metric.kind {
        MetricKind::Count => "count",
        MetricKind::Gauge => "gauge",
        MetricKind::Histogram => "histogram",
    };
    let doc = format!("{} ({})", description.value(), metric_type);

    let ref_ident = format_ident!("{}Ref", ident);
    let tagged = !tags.is_empty();

    let mut fields = Vec::new();
    let mut ref_fields = Vec::new();
    let mut borrow_fields = Vec::new();
    let mut constructor_args = Vec::new();
    let mut constructor_fields = Vec::new();
    let mut export_pairs = Vec::new();
    let mut match_pairs = Vec::new();
    for tag in tags {
        let ty = &tag.ty;
        let field = tag.alias.clone().unwrap_or_else(|| default_field_ident(ty));

        let export_key = if let Some(alias) = &tag.alias {
            let alias = alias.to_string();
            quote! { #alias }
        } else {
            quote! { <#ty as chalk_metrics::__private::MetricTag>::EXPORT_NAME }
        };

        if tag.optional {
            fields.push(quote! { pub #field: Option<#ty>, });
            ref_fields.push(quote! {
                pub #field: Option<<#ty as chalk_metrics::__private::MetricTag>::Ref<'a>>,
            });
            borrow_fields.push(quote! {
                #field: self.#field
                    .as_ref()
                    .map(<#ty as chalk_metrics::__private::MetricTag>::tag_ref),
            });
            constructor_args.push(quote! { #field: Option<#ty> });
            export_pairs.push(quote! {
                if let Some(ref value) = self.#field {
                    pairs.push((
                        #export_key,
                        chalk_metrics::__private::TagRef::export_value(value),
                    ));
                }
            });
            match_pairs.push(quote! {
                (
                    #export_key,
                    self.#field
                        .as_ref()
                        .map(chalk_metrics::__private::TagRef::value_str),
                ),
            });
        } else {
            fields.push(quote! { pub #field: #ty, });
            ref_fields.push(quote! {
                pub #field: <#ty as chalk_metrics::__private::MetricTag>::Ref<'a>,
            });
            borrow_fields.push(quote! {
                #field: <#ty as chalk_metrics::__private::MetricTag>::tag_ref(&self.#field),
            });
            constructor_args.push(quote! { #field: #ty });
            export_pairs.push(quote! {
                pairs.push((
                    #export_key,
                    chalk_metrics::__private::TagRef::export_value(&self.#field),
                ));
            });
            match_pairs.push(quote! {
                (
                    #export_key,
                    ::std::option::Option::Some(chalk_metrics::__private::TagRef::value_str(
                        &self.#field,
                    )),
                ),
            });
        }
        constructor_fields.push(quote! { #field, });
    }

    // One shared helper compares the tags, so each metric only builds a small
    // array. Metrics without tags need no call at all.
    let tags_match_body = if tags.is_empty() {
        quote! { pairs.is_empty() }
    } else {
        quote! { chalk_metrics::__private::tags_match(pairs, &[ #( #match_pairs )* ]) }
    };

    // The recording logic. Tagged metrics put it on the borrowed `Ref` struct and
    // the owned struct delegates; untagged metrics keep it on the owned struct.
    let record_method = match metric.kind {
        MetricKind::Count => quote! {
            /// Record a count increment of 1.
            pub fn record(&self) {
                self.record_value(1);
            }

            /// Record a count delta.
            pub fn record_value(&self, value: i64) {
                let hash = self.tags_hash();
                chalk_metrics::client::record_count_matched(
                    #ident::METRIC_NAME,
                    #ident::namespace(),
                    hash,
                    |pairs| self.tags_match(pairs),
                    || self.export_pairs(),
                    value,
                );
            }
        },
        MetricKind::Gauge => quote! {
            /// Record a gauge value.
            pub fn record(&self, value: f64) {
                let hash = self.tags_hash();
                chalk_metrics::client::record_gauge_matched(
                    #ident::METRIC_NAME,
                    #ident::namespace(),
                    hash,
                    |pairs| self.tags_match(pairs),
                    || self.export_pairs(),
                    value,
                );
            }
        },
        MetricKind::Histogram => quote! {
            /// Record a histogram observation.
            pub fn record(&self, value: f64) {
                self.batch_record([value]);
            }

            /// Record observations with one tag hash and series lookup. An empty batch does nothing.
            pub fn batch_record(&self, values: impl ::core::convert::AsRef<[f64]>) {
                let values = values.as_ref();
                if values.is_empty() {
                    return;
                }
                chalk_metrics::client::record_histogram_batch_matched(
                    #ident::METRIC_NAME,
                    #ident::namespace(),
                    self.tags_hash(),
                    |pairs| self.tags_match(pairs),
                    || self.export_pairs(),
                    values,
                );
            }
        },
    };

    let delegating_record_method = match metric.kind {
        MetricKind::Count => quote! {
            /// Record a count increment of 1.
            pub fn record(&self) {
                self.borrowed().record();
            }

            /// Record a count delta.
            pub fn record_value(&self, value: i64) {
                self.borrowed().record_value(value);
            }
        },
        MetricKind::Gauge => quote! {
            /// Record a gauge value.
            pub fn record(&self, value: f64) {
                self.borrowed().record(value);
            }
        },
        MetricKind::Histogram => quote! {
            /// Record a histogram observation.
            pub fn record(&self, value: f64) {
                self.borrowed().record(value);
            }

            /// Record observations with one tag hash and series lookup. An empty batch does nothing.
            pub fn batch_record(&self, values: impl ::core::convert::AsRef<[f64]>) {
                self.borrowed().batch_record(values);
            }
        },
    };

    let python_record_methods = match metric.kind {
        MetricKind::Count => quote! {
            fn record(&self) {
                self.inner.record();
            }

            fn record_value(&self, value: i64) {
                self.inner.record_value(value);
            }
        },
        MetricKind::Gauge | MetricKind::Histogram => quote! {
            fn record(&self, value: f64) {
                self.inner.record(value);
            }
        },
    };

    let python_batch_record = if matches!(metric.kind, MetricKind::Histogram) {
        quote! {
            /// Record a sequence of observations with the same tags.
            fn batch_record(&self, values: ::std::vec::Vec<f64>) {
                self.inner.batch_record(values);
            }
        }
    } else {
        quote! {}
    };

    let python_wrapper = if python_bindings {
        quote! {
            #[::pyo3::pyclass(name = #py_name, frozen)]
            #vis struct #py_ident {
                inner: #ident,
            }

            #[::pyo3::pymethods]
            impl #py_ident {
                #[new]
                fn new(#( #constructor_args ),*) -> Self {
                    Self {
                        inner: #ident {
                            #( #constructor_fields )*
                        },
                    }
                }

                #python_record_methods
                #python_batch_record
            }
        }
    } else {
        quote! {}
    };

    // The tag-dependent helpers, shared by the owned struct (untagged
    // metrics) and the `Ref` struct (tagged metrics).
    let helpers = quote! {
        /// Whether `pairs` (the tags stored for an existing series) hold the
        /// same keys and values as this struct, in `export_pairs` order.
        /// Allocation free.
        #[inline]
        fn tags_match(
            &self,
            pairs: &[(&'static str, ::std::borrow::Cow<'static, str>)],
        ) -> bool {
            #tags_match_body
        }

        #[inline]
        fn tags_hash(&self) -> u64 {
            use ::std::hash::{Hash, Hasher};
            let mut hasher = ::std::collections::hash_map::DefaultHasher::new();
            self.hash(&mut hasher);
            hasher.finish()
        }
    };

    let identity = quote! {
        /// The metric name without namespace segments.
        pub const NAME: &'static str = #name;

        const METRIC_NAME: chalk_metrics::__private::MetricName =
            chalk_metrics::__private::MetricName::new(Self::NAME);

        /// The namespace path. Empty for top-level metrics.
        #[inline]
        pub fn namespace() -> &'static [&'static str] {
            <#namespace as chalk_metrics::__private::MetricNamespace>::path()
        }
    };

    let owned_methods = if tagged {
        quote! {
            /// Returns `(export_name, value)` pairs for all set tags.
            pub fn export_pairs(&self) -> Vec<(&'static str, ::std::borrow::Cow<'static, str>)> {
                self.borrowed().export_pairs()
            }

            /// A borrowed view of these tags that records the same series
            /// without allocating.
            #[inline]
            pub fn borrowed(&self) -> #ref_ident<'_> {
                #ref_ident {
                    #( #borrow_fields )*
                }
            }

            #delegating_record_method
        }
    } else {
        quote! {
            /// Returns `(export_name, value)` pairs for all set tags.
            pub fn export_pairs(&self) -> Vec<(&'static str, ::std::borrow::Cow<'static, str>)> {
                Vec::new()
            }

            #helpers

            #record_method
        }
    };

    let ref_struct = if tagged {
        let ref_doc = format!(
            "Borrowed form of [`{ident}`]: string tags are `&str`, so recording allocates \
             nothing. It records the same series as the owned struct. Build it where \
             you record: its lifetime is invariant, so values borrowed for different \
             lifetimes do not unify."
        );
        quote! {
            #[doc = #ref_doc]
            // No `Debug`: it costs compile time for every metric, and the
            // owned struct already has it.
            #[derive(Clone, Copy, Hash)]
            #vis struct #ref_ident<'a> {
                #( #ref_fields )*
            }

            impl<'a> #ref_ident<'a> {
                /// Returns `(export_name, value)` pairs for all set tags.
                fn export_pairs(&self) -> Vec<(&'static str, ::std::borrow::Cow<'static, str>)> {
                    let mut pairs = Vec::new();
                    #( #export_pairs )*
                    pairs
                }

                #helpers

                #record_method
            }
        }
    } else {
        quote! {}
    };

    Ok(quote! {
        #[doc = #doc]
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #vis struct #ident {
            #( #fields )*
        }

        impl #ident {
            #identity

            #owned_methods
        }

        #ref_struct

        #python_wrapper
    })
}

fn default_field_ident(path: &Path) -> Ident {
    let ident = path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_else(|| "tag".to_owned());
    format_ident!("{}", to_snake_case(&ident), span = Span::call_site())
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.extend(ch.to_lowercase());
    }
    result
}
