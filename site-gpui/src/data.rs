//! Curated engineering & gameplay portfolio catalog for velumix.github.io.
//! Preserves exact public attribution boundaries (team experience metrics vs personal authorship).
use ely_core::primitives::IconName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Overview,
    Projects,
    BoidsLab,
    Experience,
    OpenSource,
    Contact,
}

impl Section {
    pub const ALL: &'static [Self] = &[
        Self::Overview,
        Self::Projects,
        Self::BoidsLab,
        Self::Experience,
        Self::OpenSource,
        Self::Contact,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Projects => "Projects",
            Self::BoidsLab => "Aquatica Boids Lab",
            Self::Experience => "Experience & Impact",
            Self::OpenSource => "Open Source",
            Self::Contact => "Contact & Profiles",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Overview => IconName::LayoutDashboard,
            Self::Projects => IconName::Folder,
            Self::BoidsLab => IconName::Sparkles,
            Self::Experience => IconName::Layers,
            Self::OpenSource => IconName::GitPullRequest,
            Self::Contact => IconName::Globe,
        }
    }

    pub fn key_hint(self) -> &'static str {
        match self {
            Self::Overview => "1",
            Self::Projects => "2",
            Self::BoidsLab => "3",
            Self::Experience => "4",
            Self::OpenSource => "5",
            Self::Contact => "6",
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Self::Overview | Self::Projects => "PORTFOLIO",
            Self::BoidsLab => "INTERACTIVE",
            Self::Experience | Self::OpenSource | Self::Contact => "BACKGROUND",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkCategory {
    All,
    AppsAndTools,
    Games,
    WebAndUi,
    Contributions,
    Saved,
}

impl WorkCategory {
    pub const ALL: &'static [Self] = &[
        Self::All,
        Self::AppsAndTools,
        Self::Games,
        Self::WebAndUi,
        Self::Contributions,
        Self::Saved,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::AppsAndTools => "apps",
            Self::Games => "games",
            Self::WebAndUi => "web",
            Self::Contributions => "oss",
            Self::Saved => "saved",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| c.id() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All work",
            Self::AppsAndTools => "Apps & tools",
            Self::Games => "Games",
            Self::WebAndUi => "Web & UI",
            Self::Contributions => "Contributions",
            Self::Saved => "Saved",
        }
    }
}

pub struct ProjectLink {
    pub label: &'static str,
    pub url: &'static str,
}

pub struct WorkItem {
    pub id: &'static str,
    pub name: &'static str,
    pub category: WorkCategory,
    pub role: &'static str,
    pub status: Option<&'static str>,
    pub discipline: &'static str,
    pub metric: Option<&'static str>,
    pub cover: Option<&'static str>,
    pub summary: &'static str,
    pub highlights: &'static [&'static str],
    pub tags: &'static [&'static str],
    pub code_title: Option<&'static str>,
    pub code_lang: Option<&'static str>,
    pub code_snippet: Option<&'static str>,
    pub primary_url: &'static str,
    pub primary_label: &'static str,
    pub links: &'static [ProjectLink],
}

pub const WORK_ITEMS: &[WorkItem] = &[
    WorkItem {
        id: "velum-code-2",
        name: "VelumCode 2.0",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: Some("Flagship"),
        discipline: "Native Rust/GPUI IDE & AI Studio",
        metric: Some("~80 MB RAM · 0.1% idle CPU"),
        cover: Some("assets/velum.svg"),
        summary: "GPU-accelerated native desktop IDE and AI studio in Rust + GPUI (~80 MB RAM at 240 Hz), with 9 AI CLI providers, 37 languages, Gojo Roblox sync, Velum Forge CAD/PBR, native wgpu viewport, and Android GPUI.",
        highlights: &[
            "Unified single-process Rust workspace (app/, backend/, mobile-gpui/, site-gpui/) with 0% idle CPU demand vsync.",
            "Hermes-inspired Chats sidebar, inline title editing, borderless thinking/tool stream, mid-turn steering, Bots Studio, Team Room, Routines, and Velum Market.",
            "Built-in standalone Gojo Roblox Studio sync, Velum Forge B-Rep CAD + Blender Cycles PBR pipeline, 9 auto-installing LSPs, and Ed25519 + SHA-256 signed auto-updater.",
        ],
        tags: &["Rust", "GPUI", "wgpu", "AI Agents", "LSP", "Android"],
        code_title: Some("watcher.rs — 0% idle OS filesystem watcher"),
        code_lang: Some("rust"),
        code_snippet: Some("pub fn start(root: PathBuf, tx: UnboundedSender<()>) -> Self {\n    let watcher = notify::recommended_watcher(move |res| {\n        if let Ok(ev) = res && any_live_path(&ev.paths) {\n            let _ = raw_tx.send(());\n        }\n    });\n    Self { _watcher: watcher, _stop_tx: Some(stop_tx) }\n}"),
        primary_url: "https://velumix.github.io/velum-code-2/",
        primary_label: "Open GPUI Website",
        links: &[
            ProjectLink { label: "GitHub Repo", url: "https://github.com/velumix/velum-code-2" },
            ProjectLink { label: "Latest Release", url: "https://github.com/velumix/velum-code-2/releases/latest" },
        ],
    },
    WorkItem {
        id: "aquatica",
        name: "Aquatica Observatory",
        category: WorkCategory::Games,
        role: "Gameplay systems engineer",
        status: None,
        discipline: "Roblox ocean exploration & boid simulation",
        metric: Some("7.0M visits · 76.9K favorites"),
        cover: Some("assets/aquatica.webp"),
        summary: "Connected underwater movement, creature boid simulation, scanning, discoveries, persistence, interface feedback, and scheduled world encounters across the Coral Sea.",
        highlights: &[
            "Force-driven custom swimming controller supporting keyboard, touch, gamepad, and VR input.",
            "Adaptive boid schooling simulation with navigation baking, obstacle avoidance, and scheduled updates.",
            "Server-authoritative phenomena, discovery persistence, achievements, and analytics.",
        ],
        tags: &["Luau", "Boids", "Parallel Luau", "Custom Controller", "Persistence"],
        code_title: Some("SwimmingController.luau"),
        code_lang: Some("lua"),
        code_snippet: Some("movementForce.Force = desiredForce\norientation.CFrame = CFrame.lookAt(position, position + direction)\nvelocity.VectorVelocity = targetVelocity"),
        primary_url: "https://www.roblox.com/games/78959878729166/Aquatica-Observatory",
        primary_label: "Open on Roblox",
        links: &[
            ProjectLink { label: "Observatory Docs", url: "/observatory/" },
        ],
    },
    WorkItem {
        id: "samurai",
        name: "Samurai DUELS",
        category: WorkCategory::Games,
        role: "Combat designer / gameplay engineer",
        status: None,
        discipline: "Timing-based PvP sword combat",
        metric: Some("37.7M visits · 123.7K likes"),
        cover: Some("assets/samurai.webp"),
        summary: "Designed fighting mechanics around readable commitment: charge a swing, control spacing, read the opponent, and win through timing rather than input spam.",
        highlights: &[
            "Charge-to-commit sword attacks with a readable risk-and-reward curve.",
            "Round-based PvP flow and strict combat-state boundaries.",
            "Responsive audiovisual feedback tuned around timing, spacing, and opponent reads.",
        ],
        tags: &["Luau", "Combat Design", "PvP", "Round Flow"],
        code_title: Some("Combat system model"),
        code_lang: Some("lua"),
        code_snippet: Some("local charge = math.clamp(now - heldAt, 0, maxCharge)\ncombat:commitSwing(aimDirection, charge)\nround:awaitResolution()"),
        primary_url: "https://www.roblox.com/games/72248722616845/Samurai-DUELS",
        primary_label: "Open on Roblox",
        links: &[],
    },
    WorkItem {
        id: "paint",
        name: "Paint And SEEK!",
        category: WorkCategory::Games,
        role: "Gameplay systems engineer",
        status: None,
        discipline: "Round-driven camouflage & seeker multiplayer",
        metric: Some("102.2M visits · 151.5K favorites"),
        cover: Some("assets/paint.webp"),
        summary: "Built round-driven camouflage gameplay where players paint themselves to blend into the map while seekers use cross-platform tools to expose them.",
        highlights: &[
            "Match orchestration across intermission, hiding, play, reveal, and resolution.",
            "Server-validated paint, projectile, inventory, marketplace, and reward systems.",
            "Cross-platform UI and input plus additional modes including Reverse Race.",
        ],
        tags: &["Luau", "State Machines", "Camouflage", "Projectiles", "Cross-Platform"],
        code_title: Some("MatchManager.luau"),
        code_lang: Some("lua"),
        code_snippet: Some("match:transitionTo(HIDING)\npaintService:lockPalette(roundPalette)\nmatch:transitionTo(SEEKING)"),
        primary_url: "https://www.roblox.com/games/78724049937437/Paint-And-SEEK",
        primary_label: "Open on Roblox",
        links: &[],
    },
    WorkItem {
        id: "garden",
        name: "Escape a Garden",
        category: WorkCategory::Games,
        role: "Gameplay & LiveOps contributor",
        status: None,
        discipline: "Progression loops & server-validated LiveOps",
        metric: Some("14.8M visits · 95.7K likes"),
        cover: Some("assets/garden.webp"),
        summary: "Contributed progression and live-operations systems that keep the garden loop moving while protecting rewards and state changes on the server.",
        highlights: &[
            "NPC chase-and-escape loops, navigation, and progression gameplay.",
            "Server-validated plant growth, rerolls, rewards, and economy integrations.",
            "Scheduled world events with replicated state and safe resolution.",
        ],
        tags: &["Luau", "LiveOps", "Progression", "Economy", "Validation"],
        code_title: Some("PlantGrower.luau"),
        code_lang: Some("lua"),
        code_snippet: Some("if not validateInteraction(player, plant) then return end\nplant:advanceGrowth(serverTime)\nrewards:grant(player, result)"),
        primary_url: "https://www.roblox.com/games/133356782383463/Escape-a-Garden",
        primary_label: "Open on Roblox",
        links: &[],
    },
    WorkItem {
        id: "ranger",
        name: "Ranger Emergency",
        category: WorkCategory::Games,
        role: "Gameplay systems engineer",
        status: None,
        discipline: "Co-op emergency simulation & vehicle physics",
        metric: Some("359K visits · Co-op Beta"),
        cover: Some("assets/ranger.webp"),
        summary: "Engineered emergency-response gameplay where wildfires, spills, and rescues grow, spread, and resolve cooperatively under server authority.",
        highlights: &[
            "Vehicle physics using local velocity, suspension, impulses, and force application.",
            "Behavior-tree responders, pathfinding, autonomous bot decisions, and creature behavior.",
            "Replicated cooperative emergency objectives and contribution scoring.",
        ],
        tags: &["Luau", "Vehicle Physics", "Behavior Trees", "Pathfinding", "Co-op"],
        code_title: Some("VehiclePhysics.luau"),
        code_lang: Some("lua"),
        code_snippet: Some("local velocity = root.CFrame:VectorToObjectSpace(root.AssemblyLinearVelocity)\nlocal motorImpulse = forward * throttle\nroot:ApplyImpulseAtPosition(motorImpulse, contactPoint)"),
        primary_url: "https://www.roblox.com/games/120488756421319/Ranger-Emergency",
        primary_label: "Open on Roblox",
        links: &[],
    },
    WorkItem {
        id: "gojo",
        name: "Gojo",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: None,
        discipline: "Roblox Studio MCP proxy & script sync",
        metric: Some("Go + Built into VelumCode 2.0"),
        cover: None,
        summary: "A compact Go proxy that connects MCP clients to Roblox Studio's local server, supervises the server process, and syncs scripts into a mapped local project (now also built standalone into VelumCode 2.0).",
        highlights: &[
            "Forwards MCP over stdio while keeping structured diagnostics cleanly on stderr.",
            "Optional process supervisor tracks Roblox Studio's lifecycle automatically.",
            "Batches script exports and splits oversized Luau sources into clean continuations.",
        ],
        tags: &["Go", "MCP", "Windows", "Roblox Studio", "Process Supervision"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/gojo",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Internal Source", url: "https://github.com/velumix/gojo/tree/main/internal" },
        ],
    },
    WorkItem {
        id: "nerve",
        name: "Nerve",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: None,
        discipline: "Typed Luau multiplayer framework",
        metric: Some("ByteNet + React + Persistence"),
        cover: None,
        summary: "A Luau framework bringing typed networking, supervised service lifecycles, persistence integrations, and React UI together for Roblox developers.",
        highlights: &[
            "Automatic server and client bootstrap with supervised service/controller lifecycles.",
            "Typed remote methods and signals with middleware, timeouts, cancellation, and per-player rate limits.",
            "Generated API documentation and automated integration tests.",
        ],
        tags: &["Luau", "ByteNet", "Networking", "React", "Framework"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/Nerve",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Documentation", url: "https://velumix.github.io/Nerve/" },
        ],
    },
    WorkItem {
        id: "abraxius-lattice",
        name: "Abraxius Lattice",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: None,
        discipline: "Native Rust Luau code intelligence",
        metric: Some("Rust · Luau C++ AST · Tantivy"),
        cover: None,
        summary: "A Rust engine for understanding Luau workspaces: syntax analysis, dependency graphs, source search, and revision tracking exposed through a native CLI and MCP bridge.",
        highlights: &[
            "Parses source through the official Luau C++ AST and extracts functions, types, references, and calls.",
            "Combines SQLite metadata, BLAKE3 content-addressed storage, and incremental Tantivy indexing.",
            "Cleanly separates native domain model from CLI, daemon, desktop, and protocol adapters.",
        ],
        tags: &["Rust", "C++ Interop", "SQLite", "Tantivy", "MCP"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/Abraxius-Lattice",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Crates", url: "https://github.com/velumix/Abraxius-Lattice/tree/main/crates" },
        ],
    },
    WorkItem {
        id: "abraxius-workspace",
        name: "Abraxius Workspace",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: None,
        discipline: "C# Agent runtime & Avalonia workstation",
        metric: Some("C# · .NET · Avalonia"),
        cover: None,
        summary: "A C# agent runtime and Avalonia workstation where parallel tasks, live execution graphs, memory, and telemetry share one runtime across desktop and CLI.",
        highlights: &[
            "Dependency-aware scheduling with bounded worker queues, cancellation, deadlines, and retries.",
            "Live execution graphs driven by immutable, frame-coalesced runtime snapshots.",
            "Shared model providers, evidence storage, and an append-only execution ledger.",
        ],
        tags: &["C#", ".NET", "Avalonia", "AI Agents", "Concurrency"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/Abraxius-Workspace",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Architecture", url: "https://github.com/velumix/Abraxius-Workspace/blob/main/docs/architecture.md" },
        ],
    },
    WorkItem {
        id: "stride",
        name: "Stride Engine",
        category: WorkCategory::Contributions,
        role: "Merged contribution",
        status: Some("2 Merged PRs"),
        discipline: "C# 3D engine UI correctness",
        metric: Some("PR #3401 & PR #3395"),
        cover: None,
        summary: "Two merged upstream fixes in the Stride game engine: keeping slider values within changing bounds and preventing NaN tick calculations on collapsed ranges.",
        highlights: &[
            "Re-coerces slider values when bounds change while preserving value-change notifications (#3401).",
            "Handles collapsed ranges without producing NaN, including negative and zero bounds (#3395).",
            "Added regression test coverage for fractional tick frequencies, subnormal values, and extreme ranges.",
        ],
        tags: &["C#", "Open Source", "UI Controls", "Regression Tests"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/stride3d/stride/pull/3401",
        primary_label: "Merged PR #3401",
        links: &[
            ProjectLink { label: "Merged PR #3395", url: "https://github.com/stride3d/stride/pull/3395" },
        ],
    },
    WorkItem {
        id: "vscodroid",
        name: "VSCodroid",
        category: WorkCategory::Contributions,
        role: "Fork development",
        status: None,
        discipline: "Android VS Code port & extension CI",
        metric: Some("Android · JS · CI"),
        cover: None,
        summary: "Fork improvements for the Android VS Code port: tighter mobile layouts, slimmer scrollbars, extension runtime compatibility, and execution tests wired into CI.",
        highlights: &[
            "Tuned editor tabs, line-number gutters, glyph margins, and scrollbar sizing for touch screens.",
            "Covered extension-host platform detection and child-process script/binary launch paths.",
            "Wired extension execution tests and manual build workflow dispatch into CI.",
        ],
        tags: &["Android", "JavaScript", "Developer Tools", "CI"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/VSCodroid",
        primary_label: "View Fork",
        links: &[
            ProjectLink { label: "Layout & Runtime Commit", url: "https://github.com/velumix/VSCodroid/commit/e98420fdc49bbf5a6add59d1adb3df61ce68f413" },
        ],
    },
    WorkItem {
        id: "claude-system",
        name: "claude-system",
        category: WorkCategory::Contributions,
        role: "Merged contribution",
        status: Some("Merged PR #24"),
        discipline: "Repository automation workflow",
        metric: Some("GitHub Actions"),
        cover: None,
        summary: "Merged GitHub Actions workflow maintaining inactive good-first issues with label-based exclusions and contributor documentation.",
        highlights: &[
            "Scopes processing strictly to good-first-issue items while excluding pull requests.",
            "Marks inactivity after 30 days, closes after 7 more, and exempts pinned / help-wanted issues.",
            "Updated contribution guide documentation alongside the merged workflow.",
        ],
        tags: &["GitHub Actions", "Automation", "Open Source"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/hariomlohardev/claude-system/pull/24",
        primary_label: "Merged PR #24",
        links: &[],
    },
    WorkItem {
        id: "projectvite",
        name: "ProjectVite",
        category: WorkCategory::WebAndUi,
        role: "Personal project",
        status: Some("Past project"),
        discipline: "Interactive React/TS UI workspace",
        metric: Some("React · TS · Playwright"),
        cover: Some("assets/projectvite-preview.jpg"),
        summary: "A React and TypeScript UI workspace featuring interactive inventory and phone interfaces, reactive bindings, scenario playback, and browser preview tooling.",
        highlights: &[
            "Inventory interactions covering search, equip, consume, split, drop, and undo with keyboard focus handling.",
            "Feature compilation, reactive state bindings, and repeatable scenario playback.",
            "Actual public browser preview screenshot (kept explicitly distinct from shipped Roblox Studio UI).",
        ],
        tags: &["React", "TypeScript", "Vite", "UI/UX", "Playwright"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/ProjectVite",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Live Preview", url: "https://velumix.github.io/ProjectVite/" },
        ],
    },
    WorkItem {
        id: "abraxius",
        name: "Abraxius",
        category: WorkCategory::AppsAndTools,
        role: "Personal project",
        status: Some("Past project"),
        discipline: "WinUI 3 + Rust desktop companion",
        metric: Some("Rust · WinUI 3 · Luau"),
        cover: None,
        summary: "A WinUI desktop companion backed by a Rust host, Node CLI, and Studio plugin connecting local dev tools to verified Luau sync and GitHub context.",
        highlights: &[
            "App-owned daemon lifecycle with taskbar, tray, health checks, and clean restarts.",
            "Revision-checked script patches and explicit handling for Studio Draft Mode edits.",
            "Read-only GitHub integration supplying repo, PR, release, and Actions context.",
        ],
        tags: &["Rust", "C#", "WinUI 3", "Node.js", "Luau"],
        code_title: None,
        code_lang: None,
        code_snippet: None,
        primary_url: "https://github.com/velumix/Abraxius",
        primary_label: "View Repository",
        links: &[
            ProjectLink { label: "Documentation", url: "https://velumix.github.io/Abraxius/" },
        ],
    },
];

pub struct ExperienceArea {
    pub title: &'static str,
    pub badge: &'static str,
    pub detail: &'static str,
    pub stack: &'static [&'static str],
}

pub const EXPERIENCE_AREAS: &[ExperienceArea] = &[
    ExperienceArea {
        title: "Native GPUI & Rust Desktop Applications",
        badge: "Flagship Focus",
        detail: "Single-process GPU-rendered desktop software (VelumCode 2.0, mobile-gpui, and GPUI WebAssembly sites), demand vsync, native wgpu rendering, and low-RAM systems.",
        stack: &["Rust", "GPUI", "wgpu", "WebAssembly", "Windows API"],
    },
    ExperienceArea {
        title: "AI Agent Studios & Code Intelligence",
        badge: "Systems",
        detail: "In-process multi-provider agent runners, mid-turn steering, MCP stdio bridges, Luau C++ AST parsing, SQLite FTS5 + Tantivy indexing, and automated Routines.",
        stack: &["MCP", "Rust", "C#", "Go", "SQLite", "Tantivy"],
    },
    ExperienceArea {
        title: "Gameplay, Simulation & LiveOps (7+ Years)",
        badge: "162M+ Team Visits",
        detail: "Force-driven custom controllers, boid flocking simulations, timing-based PvP combat, vehicle physics, behavior trees, ByteNet networking, and server-validated LiveOps.",
        stack: &["Luau", "Parallel Luau", "Physics", "Behavior Trees", "ByteNet"],
    },
    ExperienceArea {
        title: "Open-Source & UI Correctness",
        badge: "Upstream PRs",
        detail: "Merged floating-point and UI control regression fixes in Stride Engine, Android editor compatibility in VSCodroid, and repository workflow automation.",
        stack: &["C#", "Regression Tests", "GitHub Actions", "Android", "TypeScript"],
    },
];

pub fn filter_work(
    category: WorkCategory,
    query: &str,
    bookmarks: &[String],
) -> Vec<&'static WorkItem> {
    let q = query.trim().to_ascii_lowercase();
    WORK_ITEMS
        .iter()
        .filter(|item| match category {
            WorkCategory::All => true,
            WorkCategory::Saved => bookmarks.iter().any(|b| b == item.id),
            other => item.category == other,
        })
        .filter(|item| {
            q.is_empty()
                || item.name.to_ascii_lowercase().contains(&q)
                || item.discipline.to_ascii_lowercase().contains(&q)
                || item.summary.to_ascii_lowercase().contains(&q)
                || item.role.to_ascii_lowercase().contains(&q)
                || item
                    .tags
                    .iter()
                    .any(|t| t.to_ascii_lowercase().contains(&q))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{WorkCategory, filter_work};

    #[test]
    fn filters_catalog_and_bookmarks() {
        let all = filter_work(WorkCategory::All, "", &[]);
        assert_eq!(all.len(), 15);

        let gpui = filter_work(WorkCategory::All, "gpui", &[]);
        assert_eq!(gpui.len(), 1);
        assert_eq!(gpui[0].id, "velum-code-2");

        let saved = filter_work(
            WorkCategory::Saved,
            "",
            &["aquatica".to_owned(), "stride".to_owned()],
        );
        assert_eq!(saved.len(), 2);
    }
}
