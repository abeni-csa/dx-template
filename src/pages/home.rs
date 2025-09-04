use dioxus::prelude::*;

#[component]
pub fn HomePage() -> Element {
    rsx! {
        div {
            h1 {
                class:"mt-2 text-6xl tracking-tighter sm:text-8xl text-pretty",
                "Build your next idea even faster "
            }
            h1 { "My Image Library"}
            p { class: "text-base text-gray-700 leading-relaxed p-6 m-6", "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s, when an unknown printer took a galley of type and scrambled it to make a type specimen book. It has survived not only five centuries, but also the leap into electronic typesetting, remaining essentially unchanged. It was popularised in the 1960s with the release of Letraset sheets containing Lorem Ipsum passages, and more recently with desktop publishing software like Aldus PageMaker including versions of Lorem Ipsum"}
            p { "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s, when an unknown printer took a galley of type and scrambled it to make a type specimen book. It has survived not only five centuries, but also the leap into electronic typesetting, remaining essentially unchanged. It was popularised in the 1960s with the release of Letraset sheets containing Lorem Ipsum passages, and more recently with desktop publishing software like Aldus PageMaker including versions of Lorem Ipsum"}
            p { "Lorem Ipsum is simply dummy text of the printing and typesetting industry. Lorem Ipsum has been the industry's standard dummy text ever since the 1500s, when an unknown printer took a galley of type and scrambled it to make a type specimen book. It has survived not only five centuries, but also the leap into electronic typesetting, remaining essentially unchanged. It was popularised in the 1960s with the release of Letraset sheets containing Lorem Ipsum passages, and more recently with desktop publishing software like Aldus PageMaker including versions of Lorem Ipsum"}
        }
        section {
            figure {
                img {
                    src: "", alt: "",
                }
            }
            figure {
                img {
                    src: "", alt: "",
                }
            }
            figure {
                img {
                    src: "", alt: "",
                }
            }
            figure {
                img {
                    src: "", alt: "",
                }
            }
            figure {
                img {
                    src: "", alt: "",
                }
            }
            figure {
                img {
                    src: "", alt: "",
                }
            }
        }

    }
}
