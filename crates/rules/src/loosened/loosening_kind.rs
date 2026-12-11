//! `LooseningKind`: which way a change to a rule file loosened it.

use serde::Serialize;

/// What a `Loosening` reports; its serialized names are the report's names. `about` is a rule id for every kind but
/// these: the set's name for the two set kinds, the kit's name for `kit_changed`, the word "approvals" for
/// `approvals_weakened`, and the word "settings_win" for `settings_win_changed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum LooseningKind {
    /// A rule in force at the base is in neither `rules` nor `not_applicable_rules` now (removed, turned off, or
    /// retired by a newer set). `before` and `after` are None.
    #[serde(rename = "rule_gone")]
    RuleGone,
    /// A rule in force at the base is not applicable now. `after` holds now's reason; `before` is None.
    #[serde(rename = "rule_not_applicable")]
    RuleNotApplicable,
    /// A rule's severity is lower now. `before` and `after` hold the severity names ("error", "warning" or "watch").
    #[serde(rename = "severity_lowered")]
    SeverityLowered,
    /// A pattern of the base's `paths` is missing from now's non-empty `paths`. `before` holds the pattern;
    /// `after` is None.
    #[serde(rename = "path_removed")]
    PathRemoved,
    /// The base's `paths` is empty (every file) and now's is not. `before` is None; `after` holds now's
    /// patterns joined with ", ".
    #[serde(rename = "paths_limited")]
    PathsLimited,
    /// A pattern of now's `exclude` is missing from the base's. `before` is None; `after` holds the pattern.
    #[serde(rename = "exclude_added")]
    ExcludeAdded,
    /// A kit of the base's `kits` is missing from now's non-empty `kits`. `before` holds the kit; `after` is None.
    #[serde(rename = "kit_removed")]
    KitRemoved,
    /// The base's `kits` is empty (every kit) and now's is not. `before` is None; `after` holds now's kits joined
    /// with ", ".
    #[serde(rename = "kits_limited")]
    KitsLimited,
    /// A kit of now's `outside_kits` is missing from the base's. `before` is None; `after` holds the kit.
    #[serde(rename = "outside_kit_added")]
    OutsideKitAdded,
    /// An exception now that no base exception covers; `about` is its rule id. `before` is None; `after` holds its
    /// path, with its `what` in parentheses when it has one.
    #[serde(rename = "exception_added")]
    ExceptionAdded,
    /// An exception now that base exceptions cover, whose `expires` is later than the base's (the latest among the
    /// covering ones, all dated); `about` is its rule id. `before` and `after` hold the base's and now's dates as
    /// "YYYY-MM-DD".
    #[serde(rename = "expiry_later")]
    ExpiryLater,
    /// A baseline set taken at the base is not taken now. `before` holds the base's version; `after` is None.
    #[serde(rename = "set_dropped")]
    SetDropped,
    /// A baseline set is taken at a lower version now. `before` and `after` hold the base's and now's versions.
    #[serde(rename = "set_older")]
    SetOlder,
    /// A threshold param (`max_complexity`, `max_lines`, `max_nesting`, `max_ratio`, `floor`) is a higher number
    /// now. `before` and `after` hold the param with its value as TOML writes it, e.g. "max_lines = 100", so a
    /// reader can tell which param it was.
    #[serde(rename = "threshold_raised")]
    ThresholdRaised,
    /// A lint in a clippy rule's `params.allow` now that the base's lacks. `before` is None; `after` holds the lint.
    #[serde(rename = "allow_added")]
    AllowAdded,
    /// Any other difference in one key of `params`. `before` and `after` hold the key with its value as TOML writes
    /// it, e.g. `style = "strict"`, and are None on the side where the key is absent.
    #[serde(rename = "params_changed")]
    ParamsChanged,
    /// The rule's `check` differs. `before` and `after` hold the base's and now's checks.
    #[serde(rename = "check_changed")]
    CheckChanged,
    /// The rule's `engine` differs. `before` and `after` hold the engines' rule-file names.
    #[serde(rename = "engine_changed")]
    EngineChanged,
    /// The rule's `config` differs. `before` and `after` hold the base's and now's configs, None where absent.
    #[serde(rename = "config_changed")]
    ConfigChanged,
    /// The file the rule's `check` names differs in its bytes, the path unchanged. cli builds it from the files'
    /// bytes; this crate never does. `before` is None; `after` holds the path.
    #[serde(rename = "check_file_changed")]
    CheckFileChanged,
    /// The file the rule's `config` names differs in its bytes, the path unchanged. cli builds it from the files'
    /// bytes; this crate never does. `before` is None; `after` holds the path.
    #[serde(rename = "config_file_changed")]
    ConfigFileChanged,
    /// The rule's `kind` moved from quality to security. `before` holds "quality" and `after` "security".
    #[serde(rename = "kind_to_security")]
    KindToSecurity,
    /// The rule now reports only what a change adds (`only_with_base` false to true). `before` and `after` are None.
    #[serde(rename = "only_with_base_added")]
    OnlyWithBaseAdded,
    /// A kit's `paths` differ as written; `about` is the kit's name. `before` and `after` hold the base's and now's
    /// patterns joined with ", ".
    #[serde(rename = "kit_changed")]
    KitChanged,
    /// The base's `[approvals]` is gone, or its `by` moved from signature to author; `about` is "approvals".
    /// `before` holds the base's `by` ("author" or "signature"); `after` holds now's, None when it has none.
    #[serde(rename = "approvals_weakened")]
    ApprovalsWeakened,
    /// The top-level `settings_win` differs, either way; `about` is "settings_win". `before` and `after` hold the
    /// base's and now's, "project" or "tao".
    #[serde(rename = "settings_win_changed")]
    SettingsWinChanged,
}
