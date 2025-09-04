use crate::pages::{about::AboutPage, home::HomePage};
use dioxus::prelude::*;
use dioxus_logger::tracing::info;
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[component]
pub fn app_starter() -> Element {
    info!("AppStarter rendered");
    rsx! {
        document::Script {
            src: "https://cdn.jsdelivr.net/npm/@tailwindplus/elements@insiders",
            type: "module"
        }

          document::Stylesheet {
            href: TAILWIND_CSS,
            rel:"stylesheet",
            }

        Router::<URLRoute> {}
    }
}

#[derive(Routable, Clone, PartialEq)]
pub enum URLRoute {
    #[layout(NavigationLayout)]
    #[route("/")]
    HomePage {},
    #[route("/test")]
    TestPage {},
    #[route("/about")]
    AboutPage {},
}

#[component]
pub fn NavigationLayout() -> Element {
    rsx! {
        div { class: "min-h-screen flex flex-col",
            NavigationBar {},
            main { class: "flex-1",
                Outlet::<URLRoute> {}
            }
        }
    }
}

#[component]
pub fn NavigationBar() -> Element {
    rsx! {
          nav { class: "ahmd ahnt ahou bg-white",
              div { class: "ahmg ahmw ahnx ahqs ahqt",
                  div { class: "ahmm ahmt ahna",
                      div { class: "ahmm",
                          div { class: "ahmm ahmx ahmz",
                              img {
                                  alt: "Your Company",
                                  class: "ahms ahmv",
                                  src: "https://tailwindcss.com/plus-assets/img/logos/mark.svg?color=indigo&amp;shade=600",
                              }
                          }
                          div { class: "ahmn ahqn ahqo ahqr",
                              Link {
                                  class: "ahmo ahmz ahng ahnk ahnw ahoa ahoh ahoi ahoo",
                                  to: URLRoute::HomePage {},
                                  "Home"
                              }
                              Link {
                                  class: "ahmo ahmz ahng ahnl ahnw ahoa ahoh ahoi ahol ahpk ahpq",
                                  to: URLRoute::AboutPage {} ,
                                  "Team"
                              }
                              a {
                                  class: "ahmo ahmz ahng ahnl ahnw ahoa ahoh ahoi ahol ahpk ahpq",
                                  href: "#",
                                  "Projects"
                              }
                              a {
                                  class: "ahmo ahmz ahng ahnl ahnw ahoa ahoh ahoi ahol ahpk ahpq",
                                  href: "#",
                                  "Calendar"
                              }
                          }
                      }
                      div { class: "ahmn ahqn ahqo ahqq",
                          button {
                              class: "ahmd ahnd ahnu ahok ahpp ahpw ahpy ahqa",
                              r#type: "button",
                              span { class: "ahmc ahmf" }
                              span { class: "ahmb", "View notifications" }
                              svg {
                                  "aria_hidden": true,
                                  class: "ahmp",
                                  "data-slot": "icon",
                                  fill: "none",
                                  stroke: "currentColor",
                                  stroke_width: "1.5",
                                  view_box: "0 0 24 24",
                                  path {
                                      d: "M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0",
                                      stroke_linecap: "round",
                                      stroke_linejoin: "round",
                                  }
                              }
                          }
                          el-dropdown { class: "ahmd ahmj", style: "--button-width: 0px;",
                              button {
                                  aria_controls: "menu-0",
                                  aria_expanded: "false",
                                  aria_haspopup: "menu",
                                  class: "ahmd ahmm ahnd ahqb ahqc ahqe",
                                  id: "menu-button-1",
                                  popovertarget: "menu-0",
                                  r#type: "button",
                                  span { class: "ahmc ahmf" }
                                  span { class: "ahmb", "Open user menu" }
                                  img {
                                      alt: "",
                                      class: "ahmq ahnd ahnn ahov ahow ahox",
                                      src: "https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?ixlib=rb-1.2.1&amp;ixid=eyJhcHBfaWQiOjEyMDd9&amp;auto=format&amp;fit=facearea&amp;facepad=2&amp;w=256&amp;h=256&amp;q=80",
                                  }
                              }
                              el-menu {
                                  "anchor": "bottom end",
                                  aria_labelledby: "menu-button-1",
                                  class: "ahmu ahmy ahne ahnt ahny ahot ahov ahox ahoz ahpa ahpb ahqg ahqh ahqi ahqj ahqk ahql ahqm",
                                  id: "menu-0",
                                  popover: "manual",
                                  role: "menu",
                                  a {
                                      class: "ahml ahnx ahnz ahoh ahom ahpt ahpv",
                                      href: "#",
                                      id: "item-2",
                                      role: "menuitem",
                                      tabindex: "-1",
                                      "Your profile"
                                  }
                                  a {
                                      class: "ahml ahnx ahnz ahoh ahom ahpt ahpv",
                                      href: "#",
                                      id: "item-3",
                                      role: "menuitem",
                                      tabindex: "-1",
                                      "Settings"
                                  }
                                  a {
                                      class: "ahml ahnx ahnz ahoh ahom ahpt ahpv",
                                      href: "#",
                                      id: "item-4",
                                      role: "menuitem",
                                      tabindex: "-1",
                                      "Sign out"
                                  }
                              }
                          }
                      }
                      div { class: "ahmi ahmm ahmz ahqp",
                          button {
                              aria_controls: "mobile-menu",
                              aria_expanded: "false",
                              class: "ahmd ahmo ahmz ahnb ahne ahnv ahok ahpn ahpp ahpw ahpx ahqa",
                              "command": "--toggle",
                              "commandfor": "mobile-menu",
                              r#type: "button",
                              span { class: "ahmc ahme" }
                              span { class: "ahmb", "Open main menu" }
                              svg {
                                  "aria_hidden": true,
                                  class: "ahmp ahqf",
                                  "data-slot": "icon",
                                  fill: "none",
                                  stroke: "currentColor",
                                  stroke_width: "1.5",
                                  view_box: "0 0 24 24",
                                  path {
                                      d: "M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5",
                                      stroke_linecap: "round",
                                      stroke_linejoin: "round",
                                  }
                              }
                              svg {
                                  "aria_hidden": true,
                                  class: "ahmp ahpc",
                                  "data-slot": "icon",
                                  fill: "none",
                                  stroke: "currentColor",
                                  stroke_width: "1.5",
                                  view_box: "0 0 24 24",
                                  path {
                                      d: "M6 18 18 6M6 6l12 12",
                                      stroke_linecap: "round",
                                      stroke_linejoin: "round",
                                  }
                              }
                          }
                      }
                  }
              }
              el-disclosure { class: "ahml ahqp", hidden: "", id: "mobile-menu",
                  div { class: "ahnc ahob ahoe",
                      a {
                          class: "ahml ahnh ahnk ahnr ahnz ahod ahof ahog ahoi ahoq",
                          href: "#",
                          "Dashboard"
                      }
                      a {
                          class: "ahml ahnh ahnl ahnz ahod ahof ahog ahoi ahol ahpk ahpm ahpq",
                          href: "#",
                          "Team"
                      }
                      a {
                          class: "ahml ahnh ahnl ahnz ahod ahof ahog ahoi ahol ahpk ahpm ahpq",
                          href: "#",
                          "Projects"
                      }
                      a {
                          class: "ahml ahnh ahnl ahnz ahod ahof ahog ahoi ahol ahpk ahpm ahpq",
                          href: "#",
                          "Calendar"
                      }
                  }
                  div { class: "ahnf ahni ahoc ahoe",
                      div { class: "ahmm ahmz ahnx",
                          div { class: "ahmx",
                              img {
                                  alt: "",
                                  class: "ahmr ahnd ahnn ahov ahow ahox",
                                  src: "https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?ixlib=rb-1.2.1&amp;ixid=eyJhcHBfaWQiOjEyMDd9&amp;auto=format&amp;fit=facearea&amp;facepad=2&amp;w=256&amp;h=256&amp;q=80",
                              }
                          }
                          div { class: "ahmj",
                              div { class: "ahog ahoi ahon", "Tom Cook" }
                              div { class: "ahoh ahoi ahol", "tom@example.com" }
                          }
                          button {
                              class: "ahmd ahmk ahmx ahnd ahnu ahok ahpp ahpw ahpy ahqa",
                              r#type: "button",
                              span { class: "ahmc ahmf" }
                              span { class: "ahmb", "View notifications" }
                              svg {
                                  "aria_hidden": true,
                                  class: "ahmp",
                                  "data-slot": "icon",
                                  fill: "none",
                                  stroke: "currentColor",
                                  stroke_width: "1.5",
                                  view_box: "0 0 24 24",
                                  path {
                                      d: "M14.857 17.082a23.848 23.848 0 0 0 5.454-1.31A8.967 8.967 0 0 1 18 9.75V9A6 6 0 0 0 6 9v.75a8.967 8.967 0 0 1-2.312 6.022c1.733.64 3.56 1.085 5.455 1.31m5.714 0a24.255 24.255 0 0 1-5.714 0m5.714 0a3 3 0 1 1-5.714 0",
                                      stroke_linecap: "round",
                                      stroke_linejoin: "round",
                                  }
                              }
                          }
                      }
                      div { class: "ahmh ahnc",
                          a {
                              class: "ahml ahnx ahnz ahog ahoi ahol ahpn ahpr",
                              href: "#",
                              "Your profile"
                          }
                          a {
                              class: "ahml ahnx ahnz ahog ahoi ahol ahpn ahpr",
                              href: "#",
                              "Settings"
                          }
                          a {
                              class: "ahml ahnx ahnz ahog ahoi ahol ahpn ahpr",
                              href: "#",
                              "Sign out"
                          }
                      }
                  }
              }
          }
    }
}

#[component]
fn TestPage() -> Element {
    rsx! {
      h1 { class: "font-size: var(--text-xs)", "Test Works" }
    }
}
