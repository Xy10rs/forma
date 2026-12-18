# Building tools with Forma 1.1

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

Forma combines three views of a small application: the behavior graph, the application layout, and the running preview. A graph connects event values to transformations and visible outputs. Each graph becomes a tab in the generated application. This guide explains how to build and inspect that behavior before exporting it.

[Main README](../README.md) · [Русское руководство](../README.ru.md) · [Installation](INSTALL.md) · [Packages](PACKAGES.md)

## Start with a working example

**Ctrl+N** opens the template gallery. Select an example, choose the project type, optionally name it, and create the project. The graph's **+** action opens the same gallery to add another workflow to an existing project. Gallery search filters the template names and descriptions.

![Forma 1.1 template gallery](templates.png)

The gallery offers working examples with editable blocks and descriptions of what to try.

The ten new templates use vertical flow and the built-in blocks; they need no Python or inline Rust code:

| Template | Category | What to try |
| --- | --- | --- |
| Text toolbox | Text | Submit text and inspect its transformed value and statistics. |
| Tip calculator | Numbers | Move the bill-amount slider; calculate a 15% tip and total, rounded to cents. |
| Click counter | Numbers | Click to increment the count; reset it to its starting value. |
| Session list | Lists | Add values to a list, clear it, and observe the limit of 50 recent items in this template. |
| JSON inspector | Data | Submit JSON and inspect the field selected by the `/name` pointer. |
| Status dashboard | Dashboard | Watch time and the system's network availability. |
| Progress controller | Controls | Move a slider and watch a progress indicator follow its value. |
| Delayed echo | Events | Submit text and watch it arrive after a delay. |
| Keyword gate | Events | Try text with and without the configured substring. |
| Unit converter | Numbers | Convert a distance from kilometres to miles. |

The original Greeting, Text input, Switch setting, Clock and network, Python processing, and Rust processing templates remain available. An empty graph is also available: **16 prepared templates plus a blank starting point**.

Open **Preview (F5)** to try the selected example. Open **Debug preview (F8)** when you also want to see the values traveling through its graph. Closing and reopening a preview starts a fresh session.

![Text toolbox preview with uppercase output, word count, and character count](workflow-preview.png)

The Text toolbox preview uses vertical flow. One submitted value updates three visible results.

## Build a text tool from a blank graph

This example converts an input to uppercase and adds a label. It uses only built-in blocks.

1. Create an empty graph and name it **Uppercase tool**.
2. Add **Text input**, **Transform text**, **Format text**, and **Text** from the library. Library search matches block names and their descriptions.
3. Select **Transform text** and choose the `uppercase` operation. Select **Format text** and set its text to `Result: {value}`.
4. Connect **Text input → Transform text → Format text → Text**. Click a block's output port, then its destination, or select the destination in the inspector and choose **Connect to selected block**. Press Escape or click the background to cancel an unfinished connection.
5. Click the empty canvas to inspect the graph's properties. Select **Vertical flow** under **Application layout**.
6. Press **F4** and review the graph checks. Press **F8**, enter `Hello Forma`, and press Enter in the preview's input. The output should read `Result: HELLO FORMA`; the signal monitor shows the input and intermediate results.
7. Change a block setting, reopen the preview, and try again. Preview windows use the snapshot captured when they opened.
8. Save the JSON project. Choose **Build (F6)**, **Build and run (F7)**, or **Export source (Ctrl+Shift+E)** when ready.

A Text block can also be a static label with no incoming connection. Use several outgoing connections when the same input should feed more than one result. Connections must remain acyclic.

## The 24 blocks

### Events, controls, and visible outputs

| Block | Behavior |
| --- | --- |
| On open | Emits its configured value once when the application window opens. |
| Button | Emits the button's label when clicked. |
| Text | Displays its initial label or the most recently received value. |
| Clock | Emits local time when the formatted value changes. |
| Network | Emits system-level network availability at startup and when it changes. |
| Switch | Emits the project's language-specific enabled or disabled value when toggled. |
| Notification | Displays a message in preview; generated applications request a desktop notification. |
| Text input | Emits its current text when Enter is pressed. |
| Slider | Emits its initial value and every subsequent change, within Minimum and Maximum and using the configured Step. |
| Dropdown | Emits the first configured option initially and the selected option on each change. Enter options one per line. |
| Progress | Displays a finite numeric input relative to Minimum and Maximum. The visible fraction is clamped to that range. |
| Multiline input | Starts with an empty text area; **Send** emits its contents. Enter inserts a line break. |
| List | Displays incoming values as separate rows, retaining the most recent configured number of items. Use **Clear** or send `clear` to empty it. |

Progress, Text, Notification, and List are destinations. Slider, Dropdown, and the input controls produce events. The editor exposes only supported connection directions.

### Processing and conditions

| Block | Configuration and result |
| --- | --- |
| State | Replaces an incoming value with its configured text. |
| Equals | Passes the original input only on an exact, case-sensitive match. |
| Transform text | `trim`, `uppercase`, `lowercase`, `reverse`, `length`, or `words`. |
| Format text | Replaces every literal `{value}` in its text with the incoming value. A format without that marker emits a constant string. |
| Math | Applies `add`, `subtract`, `multiply`, or `divide` using Operand; `round` rounds to a whole number and `abs` takes the absolute value. |
| Contains | Passes the original input when it contains the configured substring, or when it does not contain it, according to the selected operation. Matching is case-sensitive. |
| Counter | Starts at Start value and adds Increment for each event, then emits the updated number. The reserved `reset` input returns it to Start value and emits that value. |
| Delay | Forwards each captured input after the configured number of milliseconds without blocking the interface. |
| JSON field | Reads a JSON Pointer from incoming JSON. A selected string is emitted without JSON quotes; other values are emitted as JSON. |
| Python | Sends the input to the configured Python program's stdin and forwards its stdout. |
| Rust | Compiles the configured complete Rust program, sends stdin, and forwards stdout. The inline runner supports the standard library. |

`length` counts Unicode characters rather than encoded bytes; `words` counts whitespace-separated pieces. `reverse` reverses characters. It does not preserve multi-character grapheme clusters such as every combined emoji sequence.

Math uses finite numbers with a decimal point, such as `12.5`. Invalid inputs, division by zero, and non-finite results produce an error for that branch. `round` and `abs` do not use Operand. To round money to cents, a graph can multiply by 100, round, then divide by 100, as the Tip calculator does.

Contains passes the entire original value when its condition succeeds. A filtered value ends that branch; other outgoing branches can still receive the event. Equals and Contains are both case-sensitive. Insert a case transformation first when a workflow needs a predictable case.

JSON Pointer examples:

| Pointer | Selects |
| --- | --- |
| `/name` | The `name` property of a JSON object |
| `/user/name` | A nested property |
| `/items/0` | The first item of an array |
| Empty text | The complete JSON value |

Pointers use `/` segments; `~1` represents a slash in a property name and `~0` represents a tilde. Invalid JSON or a missing pointer produces a visible branch error. For example, input `{"user":{"name":"Ada"}}` with `/user/name` emits `Ada`.

### Session state and delayed events

Counter values and List rows belong to the current preview or application session. Saving the project records its design and configuration. Reopening the preview or restarting the generated application starts new runtime state.

The reserved Counter input `reset` and List input `clear` ignore surrounding whitespace and ASCII letter case. These values perform their control action instead of being counted or appended. List also has a visible Clear button. Ordinary blank values can be appended to the list.

A List defaults to 100 items and can be configured from 1 to 1,000. It also has a 1 MiB display budget; older rows are discarded as needed. Each displayed row is shortened after 4,000 characters. The Session list template sets its limit to 50.

Signals are limited to 1 MiB. One event has a cumulative 16 MiB budget for copied signal values and diagnostics; a large input branching to many destinations can reach this limit and report an error.

Delay accepts 0–60,000 milliseconds, with at most 32 delayed events pending per graph. Each event retains the text it received. A full queue reports a dropped event; closing the preview clears pending delayed events. A zero delay still goes through the asynchronous event path.

## Configure the application layout

Click the graph background to open its properties, then choose its **Application layout**:

| Mode | Placement |
| --- | --- |
| Free placement | Uses each visible element's explicit application position and minimum size. |
| Vertical flow | Places elements in a vertical sequence, ordered by application top position, then left position. |
| Horizontal flow | Places elements in a horizontal sequence, ordered by application left position, then top position. |

The **Layout** editor changes those application positions and therefore the order in flow modes. Apply its changes to keep them; closing without applying discards that layout edit. Flow modes use natural widget sizing and the space available in the window. They arrange one sequence rather than wrapping a grid into new rows.

The graph canvas describes connections. **Arrange graph (Ctrl+Shift+A)** changes graph positions only; it preserves the application layout. The algorithm places connected blocks by dependency depth and wraps long chains within the canvas. Very large graphs that cannot fit its arrangement bounds remain unchanged with an explanation; split them into smaller workflows. The current arrangement capacity is at most 368 non-overlapping blocks, even though a graph can store more.

**Fit graph (Ctrl+0)** changes the editor view to bring the graph into view. Very large graphs can still exceed the minimum zoom. Use project search or the outline to reach a particular block.

Use **Appearance…** for colors, fonts, borders, wrapping, button styles, and embedded button images. In free placement, width controls wrapping and height is a minimum; natural GTK sizes apply when a dimension is zero. In flow modes, the layout controls sizing and order.

## Find and reuse parts of a project

**Ctrl+F** searches all graphs by graph name, block type, text, movement group, code, and dropdown options. Matching is case-insensitive. Multiple query words must all match a result. Select a result to open its graph and focus the matching block. The search window shows up to 250 results; refine a broad query to narrow them down.

**Workflow outline** lists the current graph's blocks, incoming and outgoing connection counts, and whether an event source can reach each block. Select an entry to focus it. Reachability describes connections; it does not predict which values will pass a condition.

To copy several connected blocks, give them the same nonempty **Movement group** name, select a member, and use **Ctrl+C** while the canvas has focus. **Ctrl+X** cuts the same selection. **Ctrl+V** pastes into the current graph, including a different graph in the same editor session.

The copied fragment contains connections between its own blocks. Connections to blocks outside the fragment are not copied. Cutting removes the selected blocks and their incident connections. Pasted groups receive distinct names, so dragging the copy does not move the original group. Undo is available for cuts and pastes. An ungrouped selection copies only that block.

**Ctrl+D** duplicates one block without connections. **Duplicate workflow** copies the complete graph, its connections, configuration, and application layout into another tab.

## Check a graph before building

**F4** opens static checks for the project. They inspect the graph and configuration without executing blocks or user code.

| Result | Typical cause | Next step |
| --- | --- | --- |
| Error | Unsupported block/configuration, invalid connection, cycle, or invalid range | Select the result and correct the relevant block or connection. |
| Suggestion | Event with no destination, processing block with no input, unreachable branch, unused result, empty code, or a zero divisor | Connect the intended path or change the configuration; an intentional unused branch can remain a design choice. |
| Information | Empty graph, no visible controls, constant Format text, runtime requirement, or overlapping free-placement positions | Decide whether it matches the intended design. |

Static Text labels need no event input. An unreachable branch is determined structurally. A graph with valid connections can still encounter runtime input errors, so also try realistic and invalid values in preview. After editing, use **Check again** to refresh the results.

## Inspect live signals

**F8** opens a preview snapshot and its **Signal monitor**. Interact with the preview as a user would. Each log entry identifies elapsed time, workflow, block number, stage, and a shortened value.

| Stage | Meaning |
| --- | --- |
| `input` | An event source emitted a value, or an asynchronous result resumed processing. |
| `result` | A processing block produced a value. |
| `received` | A destination received a value. |
| `filtered` | A condition stopped this branch. |
| `waiting` | A delayed event was scheduled. |
| `error` | A block could not process the input. |
| `dropped` | A bounded event queue could not accept more work. |

These stage identifiers stay consistent across interface languages. The monitor retains the latest 500 entries. **Pause log** pauses recording while the application continues running; events during the pause are not retained. **Clear** empties the log, without resetting the preview's controls, Counter, or List. Closing the signal monitor also closes its attached preview.

The monitor is useful for an input that disappears at Equals/Contains, a JSON path that does not exist, an invalid number, or a result that reaches the wrong destination. Long displayed values are shortened; the monitor is an inspection aid, not a complete data export.

## Save, export, and upgrade

Save the JSON design before distributing it. Format **5** stores the new block settings and each graph's application layout mode. Forma 1.1 reads formats **1–4**; older editors cannot read format 5. Keep an original before migrating a project that must still open in an older editor. A manual save retains the immediately previous saved bytes in `.bak`, and later saves replace that backup.

The project's signal language remains independent of the editor language. Existing Russian conditions continue to receive values such as `Да` and `Нет`; user-authored labels, code, and options are retained as written.

Source export includes the current JSON snapshot and a standalone Rust project using the same runtime. Build/Run create an export snapshot automatically. Rust/Cargo, `cc`, `pkg-config`, and GTK/Libadwaita development files are required in the build environment. Python blocks require the selected interpreter's modules. See [INSTALL.md](INSTALL.md) and the editor's environment report if a tool is missing.

Python/Rust code runs with the current user's permissions after the relevant explicit action or consent. Inline execution is limited to ten seconds, Rust compilation to thirty seconds, combined stdout/stderr to 1 MiB, and pending code events to 32 per graph. The full application build is limited to twenty minutes and a 16 MiB log.

The [1.1.0 validation record](RELEASE_1.1.0_VALIDATION.md) records the checks actually completed for the release. A successful graph check alone is not a release test result.
