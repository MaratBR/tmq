# Plan: conditional questions ("show only if")

A question can be shown only when an earlier question's answer matches.
Only discrete questions can be depended on: choice, switch, number.

## Findings that shape the design

- `SurveyStore::replace` deletes and re-inserts every section and question on save, so
  **question ids change on each save**. Drafts have no ids. A condition therefore points at
  the source's **survey-wide index** (0-based, display order). That index is the same in
  the draft, before insert and after insert, and it is the numbering error messages
  already use.
  With revisions, each save puts questions into a new revision; the index still holds
  within one revision, which is all a condition needs.
- Switches are "always answered" today (`check_answer` turns `None` into `Bool(false)`).
  Hidden switches need explicit handling.
- The answer page already recomputes state on every `input`/`change` (`on_edit`), and
  `draft::restore` fires those events. Visibility hooks into the same path.

## Model: a list of conditions per question, all must match

Built: domain (`backend/surveys/survey.rs`), `conditions` table, api views (`ConditionView`),
answer page (`ui/question.rs::shown`, initial state rendered on the server for a blank form) and
editor ("Show only if"). Sample `/s/3` uses it. The sections below are the original plan; where
they differ from the code, the code wins (several conditions per question, own table, plain
`hidden` instead of a disabled fieldset: hidden fields are removed from the submitted FormData).

- `show_if: Vec<Condition>` (at most `limits::CONDITIONS`), each on one earlier question.
  The question shows only when **every** condition matches (AND across questions; a choice
  condition's option set gives OR within one question). Empty = always shown.
- The match depends on the source's kind:
  - choice: shown if **any** of a set of options is picked (bitmask).
  - switch: shown if on, or shown if off.
  - number: shown if answered and `min <= value <= max`. Both bounds are inclusive and
    either may be open (both open = "answered").
- **Hidden means unanswered.** A hidden or unanswered source never matches, even for
  "switch off", so hidden B hides C. A hidden question is never required and its answer
  is dropped (a hidden switch stores nothing).

The schema below assumed one condition per question. With a list, store conditions in
their own table instead: `question_conditions(question_id, source, show_value, show_max)`,
`source` being the survey-wide index.

### Schema (edit `migrations/0002_surveys.sql` in place, `questions` table)

```sql
-- show_if: survey-wide index (from 0, display order) of an earlier choice,
--   switch or number question this one depends on; NULL = always shown.
--   An index, not an id: saving a survey re-inserts questions with new ids.
-- show_value: by the show_if question's kind: choice = bitmask, shown if any
--   of these options is picked; switch = 1 shown when on, 0 when off;
--   number = lowest matching answer scaled by its 10^decimals, NULL = no bound.
-- show_max: number = highest matching answer, scaled; NULL = no bound or not a number.
    show_if     INTEGER,
    show_value  INTEGER,
    show_max    INTEGER
```

Also update the `answers` comment: answers to hidden questions are not stored, and that
includes switches.

### Domain (`backend/surveys/survey.rs`)

```rust
/// Show a question only when an earlier one's answer matches.
pub struct ShowIf { pub source: usize, pub when: When }
pub enum When {
    /// Choice: any of these picked (bit i = option i).
    Picked(u64),
    /// Switch: in this state.
    Switch(bool),
    /// Number: answered and inside the bounds (inclusive, either open), at the source's scale.
    Range { min: Option<Decimal>, max: Option<Decimal> },
}
impl When { fn matches(&self, answer: Option<&AnswerValue>) -> bool; }
```

Add `show_if: Option<ShowIf>` to `Question` and `NewQuestion`.

## Backend

- **`NewSurvey::validate`**: track the kinds validated so far. Then:
  - The source must come earlier and its kind must fit the variant (`Choice`↔`Picked`,
    `Bool`↔`Switch`, `Number`↔`Range`). Otherwise return `QuestionProblem::ShowIfSource`.
  - `Picked`: the mask must be non-zero and within the option count.
  - `Range`: rescale the bounds to the source's decimals and require min ≤ max.
    Otherwise return `ShowIfValue`.
  - The editor sends the whole survey, so the following are caught on save: a changed
    source kind, fewer options, fewer decimals, or the source moved below the dependent.
- **`Survey::check_answers`**:
  - Keep the stored discrete value per question index.
  - A hidden question **silently drops** any given answer and skips the required and
    must-be-on checks. These answers are dropped rather than refused because they are
    sent before hydration and from stale drafts.
  - Visible questions run the current path.
- **store.rs**:
  - Bind and read the three columns.
  - Decoding needs the source's kind, which is already loaded because sources come
    earlier and rows arrive in order.
  - Bad values give `SurveyError::Internal`.
- **error.rs**: add `QuestionProblem::{ShowIfSource, ShowIfValue}`.
- **bootstrap.rs**: make the sample "time zone" question depend on the "call" switch.

## Api

- `survey.rs`: add `QuestionView.show_if: Option<ShowIfView { source, when: WhenView }>`,
  with number bounds as decimal text. Answer parsing is unchanged; the domain drops hidden
  answers.
- `editor.rs`: add `QuestionDraft.show_if: Option<ShowIfDraft>`. Parse bounds with
  `bound()`, and convert both ways.
- `error.rs`: word the two new problems.

## Answer page (`ui/pages/survey.rs`, `ui/question.rs`)

Pure CSS `:has()` was rejected:
- it needs a generated `<style>` per survey;
- chains need nested selectors;
- numbers can't be matched;
- CSS can't keep hidden inputs out of the submission.

So visibility is computed in the browser:

- **Before hydration every question shows** (the signal starts all-true on server and
  client, so there is no mismatch). The server ignores what doesn't apply.
- Add `shown(questions, &FormData) -> Vec<bool>` in display order:
  `vis[i] = cond.is_none_or(|c| vis[c.source] && matches(...))`.
  Use `vis[source]` explicitly, because an absent switch field would read as "off".
- In `SurveyForm`, keep a `visible: RwSignal<Vec<bool>>`. Recompute it in `on_edit`
  before `draft::save`, and after `draft::restore`.
- Wrap each question in `<fieldset class="survey__step" hidden disabled>`. A disabled
  fieldset keeps its inputs out of FormData, the draft and a native submit.
  - CSS: reset the fieldset's border, margin and padding.
- `find_missing` skips hidden questions.
- Slides mode:
  - Next and Back skip hidden steps.
  - "Last" means no visible step comes after the current one.
- The draft needs no change.

## Editor (`ui/survey_editor.rs`)

- `QuestionState` gets the following signals:
  - `show_source: Option<usize>`, the editor id of the source, which stays stable when
    questions move;
  - `show_picked: u64`;
  - `show_on: bool`;
  - `show_min` and `show_max: String`.
- Map between editor ids and flat indexes when loading and in `on_submit`. A deleted source
  maps to `None` ("Always").
- Add a `ShowIfFields` component:
  - a select with "Always", then each earlier choice, switch or number question
    ("Question n: text");
  - by the source's kind:
    - choice: a checkbox per option;
    - switch: a select with on or off;
    - number: min and max inputs.
- Errors come back through `FormStatus`, numbered by question.

## i18n

`show_if`, `show_always`, `show_if_any_of`, `show_if_on`, `show_if_off`, `q_show_if_source`,
`q_show_if_value`. Each needs an English and a Russian value.

## Tests

- **Domain, validate**: rejects a source that is the question itself or comes later,
  a non-discrete source, a mismatched variant, a zero or out-of-range mask, a bound
  with too many decimals, and min > max.
- **Domain, `check_answers`**:
  - a hidden required question (including a switch) is not required;
  - hidden answers are dropped;
  - a hidden switch stores nothing;
  - inclusive and open number bounds both work;
  - chain A → B → C with B "off".
- **Service**:
  - a create/load round trip keeps conditions;
  - an update that removes a source's options is refused;
  - `submit` stores only visible answers.
- **Api**: range bounds parse, and conditions survive the draft ↔ survey round trip.
- **Manual**:
  - toggling hides and shows questions;
  - a reload restores the draft and visibility follows;
  - slides mode skips hidden steps;
  - without JS, all questions show and submit works.

## Open questions for the owner

1. When a choice source's options are reordered or renamed, the bitmask keeps pointing at
   positions. Is that acceptable? Each edit is a new revision, so stored responses keep
   the meaning they were checked against.
2. Should a "Only if question N is …" hint show on conditional questions before hydration?
3. In slides mode, should "Step n of m" count only visible questions?
4. Should a question be able to depend on an earlier question in the same section?
5. Number with both bounds open = "shown if answered": wanted, or require one bound?
