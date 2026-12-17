//! Compositional templates: the structural skeletons of generated
//! sentences.
//!
//! Each template is a named function that fills grammatical slots
//! through the [`CompositionContext`]. Templates declare the style they
//! serve, the structural length they produce, and the fate dimensions
//! they express — the engine uses those declarations to steer selection.
//!
//! Agreement is kept safe by anchoring on first-person subjects and by
//! using modal verbs (`shall`, `must`, `can`) wherever a vocabulary noun
//! could otherwise break number agreement.

use super::composition::{ArticleKind, CompositionContext, GrammaticalRole, Phrase, Token};
use super::engine::{GenerationStyle, SentenceLength};
use crate::fate::FateDimension;
use crate::vocabulary::SemanticCategory;

/// One structural template.
pub struct TemplateDef {
    pub name: &'static str,
    pub style: GenerationStyle,
    pub length: SentenceLength,
    /// Dimensions whose intensity raises this template's selection weight.
    pub dimensions: &'static [FateDimension],
    pub build: fn(&mut CompositionContext) -> Vec<Token>,
}

/// Every template, in stable order.
pub fn all() -> &'static [TemplateDef] {
    TEMPLATES
}

/// All templates serving one style.
pub fn for_style(style: GenerationStyle) -> Vec<&'static TemplateDef> {
    TEMPLATES
        .iter()
        .filter(|template| template.style == style)
        .collect()
}

static TEMPLATES: &[TemplateDef] = &[
    // --------------------------------------------------------- Poetic
    TemplateDef {
        name: "forsaken_witness",
        style: GenerationStyle::Poetic,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Fatalism, FateDimension::Despair],
        build: forsaken_witness,
    },
    TemplateDef {
        name: "dissolves_like",
        style: GenerationStyle::Poetic,
        length: SentenceLength::Long,
        dimensions: &[FateDimension::Despair, FateDimension::Fatalism],
        build: dissolves_like,
    },
    // --------------------------------------------------- Philosophical
    TemplateDef {
        name: "neither_nor_shall",
        style: GenerationStyle::Philosophical,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Fatalism, FateDimension::Determinism],
        build: neither_nor_shall,
    },
    TemplateDef {
        name: "possess_neither",
        style: GenerationStyle::Philosophical,
        length: SentenceLength::Short,
        dimensions: &[FateDimension::Fatalism, FateDimension::Determinism],
        build: possess_neither,
    },
    TemplateDef {
        name: "all_things_proceed",
        style: GenerationStyle::Philosophical,
        length: SentenceLength::Long,
        dimensions: &[FateDimension::Determinism],
        build: all_things_proceed,
    },
    // ----------------------------------------------------- Existential
    TemplateDef {
        name: "not_the_master",
        style: GenerationStyle::Existential,
        length: SentenceLength::Long,
        dimensions: &[FateDimension::Existentialism, FateDimension::Fatalism],
        build: not_the_master,
    },
    TemplateDef {
        name: "brief_flicker",
        style: GenerationStyle::Existential,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Nihilism, FateDimension::Existentialism],
        build: brief_flicker,
    },
    TemplateDef {
        name: "amounts_to_nothing",
        style: GenerationStyle::Existential,
        length: SentenceLength::Short,
        dimensions: &[FateDimension::Nihilism],
        build: amounts_to_nothing,
    },
    // ----------------------------------------------------------- Gothic
    TemplateDef {
        name: "even_obstinate",
        style: GenerationStyle::Gothic,
        length: SentenceLength::Short,
        dimensions: &[FateDimension::Fatalism, FateDimension::Despair],
        build: even_obstinate,
    },
    TemplateDef {
        name: "sepulchral_linger",
        style: GenerationStyle::Gothic,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Despair, FateDimension::Nihilism],
        build: sepulchral_linger,
    },
    // ------------------------------------------------------------ Cosmic
    TemplateDef {
        name: "beneath_heavens",
        style: GenerationStyle::Cosmic,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Despair, FateDimension::Determinism],
        build: beneath_heavens,
    },
    TemplateDef {
        name: "universe_shall_not_bend",
        style: GenerationStyle::Cosmic,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Nihilism, FateDimension::Fatalism],
        build: universe_shall_not_bend,
    },
    // -------------------------------------------------------- Fatalistic
    TemplateDef {
        name: "written_before",
        style: GenerationStyle::Fatalistic,
        length: SentenceLength::Long,
        dimensions: &[FateDimension::Determinism, FateDimension::Fatalism],
        build: written_before,
    },
    TemplateDef {
        name: "resist_not",
        style: GenerationStyle::Fatalistic,
        length: SentenceLength::Short,
        dimensions: &[FateDimension::Defiance, FateDimension::Fatalism],
        build: resist_not,
    },
    // ---------------------------------------------------------- Literary
    TemplateDef {
        name: "dominion_shall_dissolve",
        style: GenerationStyle::Literary,
        length: SentenceLength::Medium,
        dimensions: &[FateDimension::Fatalism, FateDimension::Determinism],
        build: dominion_shall_dissolve,
    },
    TemplateDef {
        name: "whose_bound",
        style: GenerationStyle::Literary,
        length: SentenceLength::Long,
        dimensions: &[FateDimension::Existentialism, FateDimension::Fatalism],
        build: whose_bound,
    },
];

// ---------------------------------------------------------------------------
// Template bodies
// ---------------------------------------------------------------------------

/// "I remain {a forsaken witness} to {the inexorable decree} of {destiny}."
fn forsaken_witness(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::i(), Phrase::verb("remain")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Gothic,
            SemanticCategory::Helplessness,
            SemanticCategory::Emotion,
        ],
        &[SemanticCategory::Helplessness, SemanticCategory::Existence],
        0.75,
    ));
    tokens.push(Phrase::preposition("to"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Cosmic],
        &[SemanticCategory::Fate, SemanticCategory::Authority],
        0.8,
    ));
    tokens.extend(Phrase::of_phrase(
        ctx,
        &[SemanticCategory::Fate, SemanticCategory::Time],
    ));
    tokens
}

/// "Like {ash} upon {the void}, my {will} {quietly} dissolves into {eternity}."
fn dissolves_like(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::preposition("Like")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[SemanticCategory::Gothic, SemanticCategory::Cosmic],
        &[SemanticCategory::Cosmic, SemanticCategory::Gothic],
        0.7,
    ));
    tokens.push(Phrase::preposition("upon"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Cosmic],
        &[SemanticCategory::Cosmic, SemanticCategory::Time],
        0.5,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::my());
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Helplessness,
            SemanticCategory::Existence,
            SemanticCategory::Emotion,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::verb("dissolves"));
    tokens.push(Phrase::preposition("into"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Cosmic,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        &[
            SemanticCategory::Cosmic,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.6,
    ));
    tokens
}

/// "Neither my {ambition} nor my {defiance} shall alter {the decree} of {fate}."
fn neither_nor_shall(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::conjunction("Neither")];
    tokens.extend(Phrase::my_noun_phrase(
        ctx,
        GrammaticalRole::Subject,
        &[],
        &[
            SemanticCategory::Resistance,
            SemanticCategory::Authority,
            SemanticCategory::Emotion,
        ],
        0.0,
    ));
    tokens.push(Phrase::conjunction("nor"));
    tokens.extend(Phrase::my_noun_phrase(
        ctx,
        GrammaticalRole::Subject,
        &[],
        &[
            SemanticCategory::Resistance,
            SemanticCategory::Helplessness,
            SemanticCategory::Authority,
        ],
        0.0,
    ));
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::verb("alter"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Fate,
            SemanticCategory::Cosmic,
            SemanticCategory::Gothic,
        ],
        &[
            SemanticCategory::Fate,
            SemanticCategory::Authority,
            SemanticCategory::Time,
        ],
        0.8,
    ));
    tokens.extend(Phrase::of_phrase(
        ctx,
        &[SemanticCategory::Fate, SemanticCategory::Philosophy],
    ));
    tokens
}

/// "I possess neither {dominion} over {fate} nor {resignation} over {the eternity}."
fn possess_neither(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![
        Phrase::i(),
        Phrase::verb("possess"),
        Phrase::conjunction("neither"),
    ];
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Authority,
            SemanticCategory::Resistance,
            SemanticCategory::Emotion,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::preposition("over"));
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Fate,
            SemanticCategory::Time,
            SemanticCategory::Existence,
        ],
        GrammaticalRole::Object,
    ));
    tokens.push(Phrase::conjunction("nor"));
    tokens.push(Phrase::noun(
        ctx,
        &[SemanticCategory::Helplessness, SemanticCategory::Emotion],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::preposition("over"));
    tokens.push(Phrase::fixed("the", GrammaticalRole::Determiner));
    if let Some(adjective) = Phrase::adjective(
        ctx,
        &[
            SemanticCategory::Time,
            SemanticCategory::Existence,
            SemanticCategory::Cosmic,
        ],
        0.6,
    ) {
        tokens.push(adjective);
    }
    tokens.push(Phrase::noun(
        ctx,
        &[SemanticCategory::Time, SemanticCategory::Existence],
        GrammaticalRole::Object,
    ));
    tokens
}

/// "All things proceed from {a first cause}; no {rebellion} of mine shall disturb {the decree}."
fn all_things_proceed(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![
        Phrase::fixed("All", GrammaticalRole::Modifier),
        Phrase::fixed("things", GrammaticalRole::Subject),
        Phrase::verb("proceed"),
        Phrase::preposition("from"),
    ];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[SemanticCategory::Philosophy, SemanticCategory::Fate],
        &[
            SemanticCategory::Philosophy,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.7,
    ));
    tokens.push(Phrase::fixed(";", GrammaticalRole::Punctuation));
    tokens.push(Phrase::conjunction("and"));
    tokens.push(Phrase::fixed("no", GrammaticalRole::Determiner));
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Authority,
            SemanticCategory::Resistance,
            SemanticCategory::Helplessness,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::preposition("of"));
    tokens.push(Phrase::fixed("mine", GrammaticalRole::Object));
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::verb("disturb"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Philosophy],
        &[SemanticCategory::Fate, SemanticCategory::Philosophy],
        0.7,
    ));
    tokens
}

/// "I am not the master of my {demise}, but {a forsaken witness} led {quietly} by {fate}."
fn not_the_master(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![
        Phrase::i(),
        Phrase::verb("am"),
        Phrase::fixed("not", GrammaticalRole::Adverbial),
        Phrase::fixed("the", GrammaticalRole::Determiner),
        Phrase::fixed("master", GrammaticalRole::Object),
        Phrase::preposition("of"),
    ];
    tokens.extend(Phrase::my_noun_phrase(
        ctx,
        GrammaticalRole::Object,
        &[],
        &[
            SemanticCategory::Existence,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.0,
    ));
    tokens.push(Phrase::conjunction("but"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Gothic,
            SemanticCategory::Helplessness,
            SemanticCategory::Emotion,
        ],
        &[SemanticCategory::Helplessness, SemanticCategory::Existence],
        0.8,
    ));
    tokens.push(Phrase::verb("led"));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::preposition("by"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Cosmic],
        &[SemanticCategory::Fate, SemanticCategory::Time],
        0.6,
    ));
    tokens
}

/// "My {existence} is {a guttering flame} that {quietly} fades before {the void} can notice it."
fn brief_flicker(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::my()];
    tokens.push(Phrase::noun(
        ctx,
        &[SemanticCategory::Existence, SemanticCategory::Helplessness],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::verb("is"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Gothic,
            SemanticCategory::Emotion,
            SemanticCategory::Existence,
        ],
        &[SemanticCategory::Existence, SemanticCategory::Gothic],
        0.8,
    ));
    tokens.push(Phrase::marker("that"));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::verb("fades"));
    tokens.push(Phrase::preposition("before"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Subject,
        &[SemanticCategory::Cosmic, SemanticCategory::Fate],
        &[
            SemanticCategory::Cosmic,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.7,
    ));
    tokens.push(Phrase::verb("can"));
    tokens.push(Phrase::verb("notice"));
    tokens.push(Phrase::fixed("it", GrammaticalRole::Object));
    tokens
}

/// "Before {the void}, even my {sorrow} is but {a whisper}."
fn amounts_to_nothing(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::preposition("Before")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Cosmic, SemanticCategory::Fate],
        &[
            SemanticCategory::Cosmic,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.75,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::fixed("even", GrammaticalRole::Adverbial));
    tokens.push(Phrase::my());
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Authority,
            SemanticCategory::Emotion,
            SemanticCategory::Existence,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::verb("is"));
    tokens.push(Phrase::fixed("but", GrammaticalRole::Adverbial));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Helplessness,
            SemanticCategory::Gothic,
            SemanticCategory::Emotion,
        ],
        &[SemanticCategory::Helplessness, SemanticCategory::Emotion],
        0.8,
    ));
    tokens
}

/// "Even {the obstinate soul} must {quietly} surrender to {the merciless procession} of {existence}."
fn even_obstinate(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::conjunction("Even")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Subject,
        &[
            SemanticCategory::Gothic,
            SemanticCategory::Emotion,
            SemanticCategory::Existence,
        ],
        &[
            SemanticCategory::Existence,
            SemanticCategory::Cosmic,
            SemanticCategory::Helplessness,
        ],
        0.75,
    ));
    tokens.push(Phrase::verb("must"));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::verb("surrender"));
    tokens.push(Phrase::preposition("to"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Gothic],
        &[SemanticCategory::Fate, SemanticCategory::Time],
        0.8,
    ));
    tokens.extend(Phrase::of_phrase(
        ctx,
        &[
            SemanticCategory::Existence,
            SemanticCategory::Time,
            SemanticCategory::Fate,
        ],
    ));
    tokens
}

/// "In {the sepulchral silence}, I linger like {a forsaken shadow}, {quietly} forsaken by {the void}."
fn sepulchral_linger(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::preposition("In")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Gothic, SemanticCategory::Emotion],
        &[SemanticCategory::Gothic, SemanticCategory::Emotion],
        0.8,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::i());
    tokens.push(Phrase::verb("linger"));
    tokens.push(Phrase::preposition("like"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[SemanticCategory::Gothic],
        &[SemanticCategory::Gothic],
        0.8,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::verb("forsaken"));
    tokens.push(Phrase::preposition("by"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Cosmic, SemanticCategory::Fate],
        &[
            SemanticCategory::Cosmic,
            SemanticCategory::Fate,
            SemanticCategory::Time,
        ],
        0.6,
    ));
    tokens
}

/// "Beneath {the indifferent heavens}, I remain {a transient creature}, carried {helplessly} toward {eternity}."
fn beneath_heavens(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::preposition("Beneath")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Cosmic, SemanticCategory::Gothic],
        &[SemanticCategory::Cosmic],
        0.8,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::i());
    tokens.push(Phrase::verb("remain"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Gothic,
            SemanticCategory::Helplessness,
            SemanticCategory::Existence,
        ],
        &[SemanticCategory::Helplessness, SemanticCategory::Existence],
        0.75,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::verb("carried"));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::preposition("toward"));
    tokens.push(Phrase::fixed("the", GrammaticalRole::Determiner));
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Time,
            SemanticCategory::Fate,
            SemanticCategory::Existence,
        ],
        GrammaticalRole::Object,
    ));
    tokens
}

/// "{The void} shall neither acknowledge my {existence} nor bend to {the decree} of my {impotence}."
fn universe_shall_not_bend(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = Vec::new();
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Subject,
        &[SemanticCategory::Cosmic, SemanticCategory::Fate],
        &[SemanticCategory::Cosmic, SemanticCategory::Fate],
        0.7,
    ));
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::conjunction("neither"));
    tokens.push(Phrase::verb("acknowledge"));
    tokens.push(Phrase::my());
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Existence,
            SemanticCategory::Helplessness,
            SemanticCategory::Emotion,
        ],
        GrammaticalRole::Object,
    ));
    tokens.push(Phrase::conjunction("nor"));
    tokens.push(Phrase::verb("bend"));
    tokens.push(Phrase::preposition("to"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Time],
        &[SemanticCategory::Fate, SemanticCategory::Authority],
        0.7,
    ));
    tokens.push(Phrase::preposition("of"));
    tokens.push(Phrase::my());
    tokens.push(Phrase::noun(
        ctx,
        &[SemanticCategory::Helplessness, SemanticCategory::Existence],
        GrammaticalRole::Object,
    ));
    tokens
}

/// "What was written before {my first breath} shall be, and I but trace {the procession}."
fn written_before(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![
        Phrase::marker("What"),
        Phrase::verb("was"),
        Phrase::verb("written"),
        Phrase::preposition("before"),
    ];
    tokens.extend(Phrase::my_noun_phrase(
        ctx,
        GrammaticalRole::Object,
        &[],
        &[SemanticCategory::Existence, SemanticCategory::Time],
        0.0,
    ));
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::verb("be"));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::conjunction("and"));
    tokens.push(Phrase::i());
    tokens.push(Phrase::fixed("but", GrammaticalRole::Adverbial));
    tokens.push(Phrase::verb("trace"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Gothic],
        &[SemanticCategory::Fate, SemanticCategory::Time],
        0.75,
    ));
    tokens
}

/// "I raise my {defiance} against {the decree}, yet {the abyss} shall not yield."
fn resist_not(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::i(), Phrase::verb("raise"), Phrase::my()];
    tokens.push(Phrase::noun(
        ctx,
        &[SemanticCategory::Resistance, SemanticCategory::Emotion],
        GrammaticalRole::Object,
    ));
    tokens.push(Phrase::preposition("against"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Authority],
        &[
            SemanticCategory::Fate,
            SemanticCategory::Authority,
            SemanticCategory::Time,
        ],
        0.75,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::conjunction("yet"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Subject,
        &[SemanticCategory::Fate, SemanticCategory::Gothic],
        &[
            SemanticCategory::Fate,
            SemanticCategory::Time,
            SemanticCategory::Cosmic,
        ],
        0.7,
    ));
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::fixed("not", GrammaticalRole::Adverbial));
    tokens.push(Phrase::verb("yield"));
    tokens
}

/// "My {dominion}, however {stubbornly} pursued, shall dissolve before {the inexorable decree} of {fate}."
fn dominion_shall_dissolve(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::my()];
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Authority,
            SemanticCategory::Resistance,
            SemanticCategory::Emotion,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::marker("however"));
    tokens.push(Phrase::intensity_adverb(ctx));
    tokens.push(Phrase::verb("pursued"));
    tokens.push(Phrase::comma());
    tokens.push(Phrase::verb("shall"));
    tokens.push(Phrase::verb("dissolve"));
    tokens.push(Phrase::preposition("before"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[
            SemanticCategory::Fate,
            SemanticCategory::Cosmic,
            SemanticCategory::Gothic,
        ],
        &[
            SemanticCategory::Fate,
            SemanticCategory::Time,
            SemanticCategory::Authority,
        ],
        0.8,
    ));
    tokens.extend(Phrase::of_phrase(
        ctx,
        &[
            SemanticCategory::Fate,
            SemanticCategory::Philosophy,
            SemanticCategory::Time,
        ],
    ));
    tokens
}

/// "I am {a forsaken vessel} whose {will} is bound to {the decree} that cannot outlast it."
fn whose_bound(ctx: &mut CompositionContext) -> Vec<Token> {
    let mut tokens = vec![Phrase::i(), Phrase::verb("am")];
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Indefinite,
        GrammaticalRole::Object,
        &[SemanticCategory::Gothic, SemanticCategory::Helplessness],
        &[SemanticCategory::Helplessness, SemanticCategory::Existence],
        0.8,
    ));
    tokens.push(Phrase::marker("whose"));
    tokens.push(Phrase::noun(
        ctx,
        &[
            SemanticCategory::Helplessness,
            SemanticCategory::Resistance,
            SemanticCategory::Existence,
        ],
        GrammaticalRole::Subject,
    ));
    tokens.push(Phrase::verb("is"));
    tokens.push(Phrase::verb("bound"));
    tokens.push(Phrase::preposition("to"));
    tokens.extend(Phrase::noun_phrase(
        ctx,
        ArticleKind::Definite,
        GrammaticalRole::Object,
        &[SemanticCategory::Fate, SemanticCategory::Time],
        &[
            SemanticCategory::Fate,
            SemanticCategory::Time,
            SemanticCategory::Authority,
        ],
        0.7,
    ));
    tokens.push(Phrase::marker("that"));
    tokens.push(Phrase::verb("cannot"));
    tokens.push(Phrase::verb("outlast"));
    tokens.push(Phrase::fixed("it", GrammaticalRole::Object));
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateIntensity;
    use crate::generator::engine::GenerationSettings;
    use crate::generator::randomizer::FateRng;
    use crate::generator::semantics::Semantics;
    use std::sync::OnceLock;

    static SEMANTICS: OnceLock<Semantics> = OnceLock::new();
    static INTENSITY: OnceLock<FateIntensity> = OnceLock::new();
    static SETTINGS: OnceLock<GenerationSettings> = OnceLock::new();

    fn context(rng: &mut FateRng) -> CompositionContext<'_> {
        CompositionContext {
            semantics: SEMANTICS.get_or_init(Semantics::curated),
            intensity: INTENSITY.get_or_init(FateIntensity::submission),
            settings: SETTINGS.get_or_init(GenerationSettings::default),
            rng,
            used_words: Vec::new(),
            recent_words: Vec::new(),
        }
    }

    #[test]
    fn every_template_is_registered_exactly_once() {
        assert_eq!(all().len(), 16);
        let mut names: Vec<_> = all().iter().map(|t| t.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 16, "duplicate template name");
    }

    #[test]
    fn every_style_has_at_least_two_templates() {
        for style in GenerationStyle::ALL {
            assert!(
                for_style(style).len() >= 2,
                "style {style:?} has too few templates"
            );
        }
    }

    #[test]
    fn every_template_composes_a_nonempty_token_stream() {
        for template in all() {
            for seed in 0..12u64 {
                let mut rng = FateRng::with_seed(seed * 101 + 7);
                let mut ctx = context(&mut rng);
                let tokens = (template.build)(&mut ctx);
                assert!(
                    tokens.len() >= 5,
                    "template {} produced only {} tokens",
                    template.name,
                    tokens.len()
                );
                assert!(
                    tokens.iter().any(|t| t.role == GrammaticalRole::Subject),
                    "template {} has no subject",
                    template.name
                );
                assert!(
                    tokens.iter().any(|t| t.role == GrammaticalRole::Verb),
                    "template {} has no verb",
                    template.name
                );
            }
        }
    }
}
