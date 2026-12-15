use cosplay_xml::Description;
use quote::quote;

pub struct DocumentationItem;

impl DocumentationItem {
    pub fn quote_inner(description: Option<&Description>) -> Option<proc_macro2::TokenStream> {
        description.map(|description| Self::quote(description, false))
    }

    pub fn quote_outer(description: Option<&Description>) -> Option<proc_macro2::TokenStream> {
        description.map(|description| Self::quote(description, true))
    }

    pub fn quote(description: &Description, outer_attribute: bool) -> proc_macro2::TokenStream {
        let Description { summary, text } = description;

        let mut lines = Vec::<String>::new();

        if let Some(summary) = &summary {
            let mut chars = summary.chars();

            if let Some(first) = chars.next() {
                let title = format!(" {}{}.", first.to_uppercase(), chars.as_str());
                lines.push(escape_brackets(&title));
            };
        }

        if let Some(text) = &text {
            for line in text.lines() {
                let line = escape_brackets(line.trim());
                lines.push(format!(" {}", line.trim()));
            }
        }

        lines.pop_if(|last| last.trim() == "");

        return match outer_attribute {
            true => quote! {
                #( #[doc = #lines] )*
            },
            false => quote! { #( #![doc = #lines] )* },
        };

        /// To prevent `cargo doc` from marking them as broken links.
        fn escape_brackets(line: &str) -> String {
            line.replace('[', "\\[").replace(']', "\\]")
        }
    }
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;

    fn mock_doc(outer_attribute: bool) -> proc_macro2::TokenStream {
        let description = Description {
            summary: Some("some title".to_string()),
            text: Some("\n\tA body.\n".to_string()),
        };

        DocumentationItem::quote(&description, outer_attribute)
    }

    #[test]
    fn outer() {
        let doc = mock_doc(true);

        let actual = prettyplease::unparse(&parse_quote! {
            #doc
            struct Foo;
        });

        let expected = indoc::indoc! {"
            /// Some title.
            ///
            /// A body.
            struct Foo;
        "};

        assert_eq!(expected, actual);
    }

    #[test]
    fn inner() {
        let doc = mock_doc(false);

        let actual = prettyplease::unparse(&parse_quote! {
            mod foo {
                #doc
            }
        });

        let expected = indoc::indoc! {"
            mod foo {
                //! Some title.
                //!
                //! A body.
            }
        "};

        assert_eq!(expected, actual);
    }

    #[test]
    fn escape_bracket() {
        let doc = DocumentationItem::quote(
            &Description {
                summary: Some("[1] Title".to_string()),
                text: Some("\n\tA body with a link [0:30].\n".to_string()),
            },
            true,
        );

        let actual = prettyplease::unparse(&parse_quote! {
            #doc
            struct Foo;
        });

        let expected = indoc::indoc! {"
            /// \\[1\\] Title.
            ///
            /// A body with a link \\[0:30\\].
            struct Foo;
        "};

        assert_eq!(expected, actual);
    }
}
