use strum_macros::EnumIter;

use crate::command::PlanckWorkbenchCommand;

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter)]
pub enum PaletteKind {
    PaletteHelp,
    File,
    Line,
    Command,
    Workspace,
    Reference,
    DocumentSymbol,
    WorkspaceSymbol,
    Run,
    ColorTheme,
    IconTheme,
    Language,
    LineEnding,
    SCMReferences,
    CompareRevision,
    TerminalProfile,
    DiffFiles,
    HelpAndFile,
}

impl PaletteKind {
    /// The symbol/prefix that is used to signify the behavior of the palette.
    pub fn symbol(&self) -> &'static str {
        match &self {
            // Sublime Text's `:` and `@`, VS Code's `>` for commands.
            PaletteKind::PaletteHelp => "?",
            PaletteKind::Line => ":",
            PaletteKind::DocumentSymbol => "@",
            PaletteKind::WorkspaceSymbol => "#",
            PaletteKind::Workspace => "%",
            PaletteKind::Command => ">",
            PaletteKind::TerminalProfile => "<",
            PaletteKind::File
            | PaletteKind::Reference
            | PaletteKind::Run
            | PaletteKind::ColorTheme
            | PaletteKind::IconTheme
            | PaletteKind::Language
            | PaletteKind::LineEnding
            | PaletteKind::SCMReferences
            | PaletteKind::CompareRevision
            | PaletteKind::HelpAndFile
            | PaletteKind::DiffFiles => "",
        }
    }

    /// Extract the palette kind from the input string. This is most often a prefix.
    pub fn from_input(input: &str) -> PaletteKind {
        match input {
            _ if input.starts_with('?') => PaletteKind::PaletteHelp,
            _ if input.starts_with(':') => PaletteKind::Line,
            _ if input.starts_with('@') => PaletteKind::DocumentSymbol,
            _ if input.starts_with('#') => PaletteKind::WorkspaceSymbol,
            _ if input.starts_with('%') => PaletteKind::Workspace,
            _ if input.starts_with('>') => PaletteKind::Command,
            _ if input.starts_with('<') => PaletteKind::TerminalProfile,
            _ => PaletteKind::File,
        }
    }

    /// Get the [`PlanckWorkbenchCommand`] that opens this palette kind, if one exists.
    pub fn command(self) -> Option<PlanckWorkbenchCommand> {
        match self {
            PaletteKind::PaletteHelp => Some(PlanckWorkbenchCommand::PaletteHelp),
            PaletteKind::Line => Some(PlanckWorkbenchCommand::PaletteLine),
            PaletteKind::DocumentSymbol => {
                Some(PlanckWorkbenchCommand::PaletteSymbol)
            }
            PaletteKind::WorkspaceSymbol => {
                Some(PlanckWorkbenchCommand::PaletteWorkspaceSymbol)
            }
            PaletteKind::Workspace => Some(PlanckWorkbenchCommand::PaletteWorkspace),
            PaletteKind::Command => Some(PlanckWorkbenchCommand::PaletteCommand),
            PaletteKind::File => Some(PlanckWorkbenchCommand::Palette),
            PaletteKind::HelpAndFile => {
                Some(PlanckWorkbenchCommand::PaletteHelpAndFile)
            }
            PaletteKind::Reference => None, // InternalCommand::PaletteReferences
            PaletteKind::Run => Some(PlanckWorkbenchCommand::PaletteRun),
            PaletteKind::ColorTheme => {
                Some(PlanckWorkbenchCommand::ChangeColorTheme)
            }
            PaletteKind::IconTheme => Some(PlanckWorkbenchCommand::ChangeIconTheme),
            PaletteKind::Language => {
                Some(PlanckWorkbenchCommand::ChangeFileLanguage)
            }
            PaletteKind::LineEnding => {
                Some(PlanckWorkbenchCommand::ChangeFileLineEnding)
            }
            PaletteKind::SCMReferences => {
                Some(PlanckWorkbenchCommand::PaletteSCMReferences)
            }
            PaletteKind::CompareRevision => {
                Some(PlanckWorkbenchCommand::PaletteCompareRevision)
            }
            PaletteKind::TerminalProfile => None, // InternalCommand::NewTerminal
            PaletteKind::DiffFiles => Some(PlanckWorkbenchCommand::DiffFiles),
        }
    }

    // pub fn has_preview(&self) -> bool {
    //     matches!(
    //         self,
    //         PaletteType::Line
    //             | PaletteType::DocumentSymbol
    //             | PaletteType::WorkspaceSymbol
    //             | PaletteType::GlobalSearch
    //             | PaletteType::Reference
    //     )
    // }

    pub fn get_input<'a>(&self, input: &'a str) -> &'a str {
        match self {
            PaletteKind::File
            | PaletteKind::Reference
            | PaletteKind::Run
            | PaletteKind::ColorTheme
            | PaletteKind::IconTheme
            | PaletteKind::Language
            | PaletteKind::LineEnding
            | PaletteKind::SCMReferences
            | PaletteKind::CompareRevision
            | PaletteKind::HelpAndFile
            | PaletteKind::DiffFiles => input,
            PaletteKind::PaletteHelp
            | PaletteKind::Command
            | PaletteKind::Workspace
            | PaletteKind::DocumentSymbol
            | PaletteKind::WorkspaceSymbol
            | PaletteKind::Line
            | PaletteKind::TerminalProfile
            // | PaletteType::GlobalSearch
             => input.get(1..).unwrap_or(""),
        }
    }

    /// Get the palette kind that it should be considered as based on the current
    /// [`PaletteKind`] and the current input.
    pub fn get_palette_kind(&self, input: &str) -> PaletteKind {
        if self == &PaletteKind::HelpAndFile && input.is_empty() {
            return *self;
        }

        if self != &PaletteKind::File
            && self != &PaletteKind::HelpAndFile
            && self.symbol() == ""
        {
            return *self;
        }

        PaletteKind::from_input(input)
    }
}
