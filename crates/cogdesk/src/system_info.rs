        //! Cogdesk OS identity information for the System Information screen.
        use std::{env, fs};

        pub const COGDESK_NAME: &str = "Cogdesk OS";
        pub const BUILD_NUMBER: &str = env!("CARGO_PKG_VERSION");
        pub const APP_ICON_PATH: &str = "assets/branding/cogdesk-terminal-logo.png";

        #[derive(Debug, Clone, Default, PartialEq, Eq)]
        pub struct SystemInfo {
            pub platform: String,
            pub os_release: String,
            pub kernel: String,
            pub architecture: String,
        }

        impl SystemInfo {
            /// Report Cogdesk identity while showing the host kernel accurately.
            pub fn collect() -> Self {
                Self {
                    platform: COGDESK_NAME.into(),
                    os_release: BUILD_NUMBER.into(),
                    kernel: read_kernel().unwrap_or_else(|| "Unavailable".into()),
                    architecture: env::consts::ARCH.into(),
                }
            }
        }

        fn read_kernel() -> Option<String> {
            fs::read_to_string("/proc/sys/kernel/osrelease")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        }

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn reports_cogdesk_identity_not_host_platform() {
                let info = SystemInfo::collect();
                assert_eq!(info.platform, "Cogdesk OS");
                assert_eq!(info.os_release, env!("CARGO_PKG_VERSION"));
                assert_eq!(info.architecture, env::consts::ARCH);
                assert!(!info.kernel.is_empty());
            }

            #[test]
            fn branding_identifies_project() {
                assert_eq!(COGDESK_NAME, "Cogdesk OS");
                assert_eq!(APP_ICON_PATH, "assets/branding/cogdesk-terminal-logo.png");
            }
        }
