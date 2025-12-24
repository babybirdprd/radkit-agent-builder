use dioxus::prelude::*;
use api::model::AgentConfig;

#[component]
pub fn Home() -> Element {
    let mut config = use_signal(|| AgentConfig::default());
    let mut selected_ext = use_signal(|| None::<api::model::Extension>);
    let mut terminal_logs = use_signal(|| Vec::<String>::new());

    // Sync config from server (mock for now, ideally use server function or resource)
    // use_effect(move || { ... });

    rsx! {
        div { class: "flex h-screen bg-[#0b0e14] text-gray-300 font-mono overflow-hidden",

            // 1. LEFT PANEL: Registry & Settings
            aside { class: "w-80 border-r border-gray-800 bg-[#11141b] flex flex-col",
                div { class: "p-4 border-b border-gray-800",
                    h2 { class: "text-blue-500 text-xs font-bold uppercase tracking-widest", "Architect Registry" }
                }
                // Provider Settings
                div { class: "p-4 space-y-3 border-b border-gray-800",
                    input {
                        class: "w-full bg-gray-900 border border-gray-700 p-2 rounded text-xs",
                        placeholder: "Model (e.g. gpt-4o)",
                        value: "{config().model}",
                        oninput: move |e| config.write().model = e.value()
                    }
                    input {
                        class: "w-full bg-gray-900 border border-gray-700 p-2 rounded text-xs",
                        r#type: "password",
                        placeholder: "API Key",
                        oninput: move |e| config.write().api_key = e.value()
                    }
                }
                // Extension List
                div { class: "flex-1 overflow-y-auto p-2",
                    for ext in config().extensions {
                        div {
                            class: "p-3 mb-2 rounded bg-gray-800/50 border border-gray-700 hover:border-blue-500 cursor-pointer",
                            onclick: move |_| selected_ext.set(Some(ext.clone())),
                            div { class: "text-sm font-bold", "{ext.id}" }
                            div { class: "text-[10px] text-gray-500", "{ext.description}" }
                        }
                    }
                }
            }

            // 2. CENTER: Visual Stage & Console
            main { class: "flex-1 flex flex-col",
                // Command Console
                header { class: "h-20 border-b border-gray-800 flex items-center px-8",
                    span { class: "text-blue-500 mr-4", "λ" }
                    input {
                        class: "flex-1 bg-transparent text-xl outline-none",
                        placeholder: "Architect, build a new tool to...",
                        onkeypress: move |e| {
                            if e.key() == Key::Enter {
                                // TODO: Trigger Radkit Loop
                                terminal_logs.write().push("Initiating research cycle...".into());
                            }
                        }
                    }
                }
                // Visual Canvas (SVG)
                div { class: "flex-1 bg-[#0b0e14] relative p-8",
                    div { class: "w-full h-full border border-gray-800 rounded-2xl bg-[#0f1219] shadow-inner",
                        // TODO: Map Action::Draw shapes here
                    }
                }
            }

            // 3. RIGHT PANEL: Thought Stream & Code Editor
            aside { class: "w-96 border-l border-gray-800 bg-[#11141b] flex flex-col",
                if let Some(ext) = selected_ext() {
                    div { class: "flex-1 flex flex-col",
                        div { class: "p-4 border-b border-gray-800 flex justify-between",
                            span { class: "text-xs font-bold text-green-500", "SOURCE: {ext.id}" }
                            button { onclick: move |_| selected_ext.set(None), "×" }
                        }
                        pre { class: "flex-1 p-4 text-[11px] text-green-400 overflow-auto", "{ext.rhai_code}" }
                    }
                } else {
                    div { class: "p-4 text-xs text-gray-500 uppercase font-bold", "Thought Stream" }
                    div { class: "flex-1 p-4 space-y-2 overflow-y-auto",
                        for log in terminal_logs() {
                            div { class: "text-[10px] text-gray-400", "> {log}" }
                        }
                    }
                }
            }
        }
    }
}
