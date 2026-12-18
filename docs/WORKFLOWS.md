# Forma block and data reference

For the integrated Forma 1.3 workspaces, nested interfaces, 43 block types, actions, bindings and components, start with the [Studio guide](STUDIO.md). This document retains the detailed reference for the original 29 graph/data blocks and the earlier single-screen templates. Forma now starts with the two-screen Studio project.

> **AI assistance disclosure:** Forma's own code, documentation, and release materials were written with the help of artificial intelligence (AI).

Forma combines three views of a small application: the behavior graph, the application layout, and the running preview. A graph connects event values to transformations and visible outputs. Each graph becomes a tab in the generated application. This guide explains how to build and inspect that behavior before exporting it.

[Main README](../README.md) · [Русское руководство](../README.ru.md) · [Installation](INSTALL.md) · [Packages](PACKAGES.md)

## Start with a working example

**Ctrl+N** opens the template gallery. Select an example, choose the project type, optionally name it, and create the project. The graph's **+** action opens the same gallery to add another workflow to an existing project. Gallery search filters the template names and descriptions.

![Forma template gallery](templates.png)

The gallery offers working examples with editable blocks and descriptions of what to try.

These ten templates use vertical flow and the built-in blocks; they need no Python or inline Rust code:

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

The original Greeting, Text input, Switch setting, Clock and network, Python processing, and Rust processing templates remain available. The **20 earlier prepared templates and a blank starting point** sit alongside the complete two-screen Studio project described in the [Studio guide](STUDIO.md).

Four additional templates demonstrate the 1.2 data and control-flow features:

| Template | What to try |
| --- | --- |
| Task planner | Add, edit, complete, filter, and delete tasks; reopen the preview to see saved records. |
| Remembered greeting | Submit a name, close the preview, and reopen it to restore the greeting from a saved Text variable. |
| Price and quantity | Change the two sliders, then press Calculate; A and B hold their current numbers and Run performs the multiplication. |
| Number branches | Submit a positive number, zero, a negative number, and invalid text to exercise Yes, No, and Error outputs. |

The initial editor project is the two-screen Studio project. Task planner and the other earlier templates remain available in the gallery. Templates that need variables add their definitions to the project. When a name is already in use, a numbered name is chosen so each added workflow has separate data bindings.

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

## The original 29 graph and data blocks

The [Studio guide's expanded library](STUDIO.md#the-expanded-element-library) describes the fourteen additional containers and GTK elements introduced in 1.3.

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
| Record list | Edits records in a List variable. Add, edit, complete, filter, and delete records; accepted changes emit the complete record array as JSON. |

Progress, Text, Notification, and ordinary List are destinations. Slider, Dropdown, and the input controls produce events. Record list is both a source and a destination: its own controls edit records, and incoming text adds a record. The editor exposes only supported connection directions.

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
| Read variable | Emits its variable at startup, on an accepted change, and when it receives a trigger. |
| Write variable | Converts input to the selected variable's type, commits it, and emits the accepted value. Conversion and storage failures use Error. |
| Branch | Sends the original input through Yes or No according to a text, numeric, or empty-value comparison. |
| Calculate | Remembers finite numbers at A and B, then emits the selected arithmetic result when Run receives an event. |

`length` counts Unicode characters rather than encoded bytes; `words` counts whitespace-separated pieces. `reverse` reverses characters. It does not preserve multi-character grapheme clusters such as every combined emoji sequence.

Math uses finite numbers with a decimal point, such as `12.5`. Invalid inputs, division by zero, and non-finite results use an Error connection when present; otherwise a visible error stops the affected branch. `round` and `abs` do not use Operand. To round money to cents, a graph can multiply by 100, round, then divide by 100, as the Tip calculator does.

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

Signals are limited to 1 MiB. A graph dispatch has a cumulative 16 MiB budget for copied signal values and diagnostics; a large input branching to many destinations can reach this limit and report an error. Resumed signals from variable observers, code, and delays share a further 512-emission/16 MiB chain budget, so indirect variable feedback cannot restart the limit. The application queue is also bounded to 512 pending signals and 16 MiB.

Delay accepts 0–60,000 milliseconds, with at most 32 delayed events pending per graph. Each event retains the text it received. A full queue reports a dropped event; closing the preview clears pending delayed events. A zero delay still goes through the asynchronous event path.

## Application variables and storage

Choose **Application variables** from the Variables control. A definition contains a name, type, initial value, and **Save between application runs** setting. Variables are shared by all graphs in that application window. Read variable blocks observe accepted changes across graphs; Record list views bound to the same variable refresh together.

| Type | Input and initial-value format | Output |
| --- | --- | --- |
| Text | Literal text; spaces and line breaks are preserved. | Plain text, without JSON quotes. |
| Number | A finite JSON number, such as `12.5` or `-2`. | A JSON number. |
| Boolean | `true`/`false`, `Yes`/`No`, or `Да`/`Нет`; case and surrounding whitespace are ignored. Numeric `1`/`0` and other words are rejected. | Canonical `true` or `false`. |
| List | A JSON array, such as `[]` or `[1,2,3]`. | JSON. |
| Object | A JSON object, such as `{"name":"Ada"}`. | JSON. |

Use 1–64 ASCII characters for names: start with a letter or underscore and continue with letters, digits, or underscores. A project supports at most 256 definitions. The editor fixes the name and type after creation; creating a different name or type uses a new definition. A definition that is still bound to a block cannot be removed until the block's binding changes.

An initial value is used when a variable has no saved value. Changing an initial value leaves existing saved values alone. Nonpersistent variables start from their initial values in each preview/application session. Disabling persistence does not remove the old disk value; enabling it again restores that value. Removing a definition preserves the corresponding disk entry, so a later compatible definition can recover it.

### Where values live

The project stores definitions and a stable `data_id`. Runtime values live separately:

| Context | Path |
| --- | --- |
| Preview and debug preview | `$XDG_DATA_HOME/forma/previews/<data_id>/data.json` |
| Exported application, including Build and run | `$XDG_DATA_HOME/forma/apps/<data_id>/data.json` |

The `XDG_DATA_HOME` fallback is `~/.local/share`. `FORMA_APP_DATA_DIR` replaces the `forma` base directory, while preserving the `previews`/`apps` and `<data_id>` suffixes. The selected root must be an absolute path without parent traversal.

New projects receive distinct identities. Save, Save as, export, and rebuild preserve the identity. Copies of the same project therefore share saved values within the same namespace. Preview values stay in the preview namespace and are not included in source exports or release packages. Save the project to keep its identity before relying on preview data across editor sessions. Opening a preview of an unsaved project with persistent variables marks the project as changed and records it for recovery, so the normal save prompt also protects access to those preview records.

Only persistent variables are written to disk. Their accepted changes are written when the action succeeds, rather than waiting for the window to close. Writes use a private temporary file, sync it, and atomically replace the previous data file. Newly created data directories and files use private permissions. Existing files and directories are checked; symbolic-link storage paths are rejected.

An OS advisory lock coordinates saves, and the loaded file bytes are compared with the current bytes before replacement. If another instance changed the data, this instance reports a conflict; reopen the application to load the new values before retrying. The `.data.lock` sidecar can remain on disk: the lock itself is released when its file handle closes, including process exit.

Corrupt JSON, incompatible saved types, unsupported storage versions, and oversized data produce a visible load error. The application disables data-changing actions for that session and leaves the original file untouched. Filtering and inspecting a record view remain available. Inspect or restore the affected data file separately, then reopen the preview/application; changing a project default is not a repair for an incompatible saved value.

Each variable value, the serialized combined current values, and the storage document are bounded to 1 MiB, including JSON escaping and metadata. Preserved entries for removed definitions still count toward the stored document's limit.

### Make a saved task list from a blank project

1. Create an empty Application project and open **Application variables**.
2. Add `tasks`, choose **List**, enter `[]`, and enable **Save between application runs**.
3. Add a **Record list** block and select `tasks` in its Variable field.
4. Choose **Vertical flow** and save the project JSON.
5. Open **F5**, type a task in the list's add field, and press Enter or the add button.
6. Edit a row and press Enter or its Save button. Use its checkbox to change completion and its Delete button to remove it.
7. Try **All records**, **Active records**, and **Completed records**. The counters describe the whole list; the filter changes only its visible rows.
8. Close and reopen the preview. Accepted records and their completion state should return.
9. Build and run with **F7**. This application starts with its own saved-data namespace; add a record there, close it, and run it again.

The built-in **Task planner** template creates these definitions and controls for you.

![Task planner preview with two active records and one completed record](tasks-preview.png)

The preview shows editable records, completion controls, a filter, and counts for the complete list. Its status label follows the Record list's Value output; the graph also has a separate Error connection.

A record has the JSON shape `{"id":"record-...","text":"Buy milk","done":false}`. IDs are unique and stable when editing or marking a record. The list starts from `[]`; a Write variable block can replace it with an array of valid records. All views bound to that variable must accept the record structure. If their configured capacities differ, the smallest capacity limits additions. Lowering a capacity below the saved list length preserves existing records and still permits editing, marking, and deleting them; additions are rejected until the list fits the configured limit.

Record list accepts nonblank text up to 4,096 UTF-8 bytes per record and a configurable 1–1,000 records, with 100 by default. Reaching capacity rejects an addition and preserves existing records. Incoming text adds one record; `clear` is ordinary record text here. The older **List** block retains its distinct temporary-display behavior and reserved `clear` command.

## Named connections and form logic

On the canvas, click the desired output port and then the destination's input port. Branch displays Yes, No, and Error; Calculate displays A, B, and Run. Alternatively, select a source block and use **Output** plus **Destination and input** in the inspector, then **Connect to selected block**. The list includes each valid destination port. Connection captions preserve the chosen ports through save, copy/paste, and source export.

Clicking a destination block's body uses its default input: Value for ordinary blocks, Run for Calculate. Choose a named port directly when setting A or B. More than one connection between the same blocks is allowed when its port pair differs; an identical connection or a graph cycle is rejected.

### Conditions and failures

Branch preserves the input value and chooses an output:

| Operation | Yes means |
| --- | --- |
| `equals` / `not_equals` | Exact text equality / inequality with the block's text. |
| `contains` / `not_contains` | The input contains / does not contain the block's text. |
| `greater` / `less` | A finite numeric input is strictly greater / less than Numeric comparison. |
| `is_empty` / `is_not_empty` | The input is empty / nonempty after trimming whitespace. |

Text comparisons are case-sensitive. The other result follows No. Invalid numeric input follows Error when connected; a missing error handler leaves a visible error. The original Equals and Contains blocks retain their filter behavior.

Supported processing, code, variable, delay, and record blocks also expose Error. Connect it to a Text, Notification, or another suitable block to handle a failure. Handling an error sends the error text along that connection and records it in the signal monitor. The success output does not fire for the failed operation.

### Calculate with two inputs

Calculate has **A**, **B**, and **Run**. A and B accept finite numbers and remember the latest valid value for the current session. Their arrival is shown as `latched` in the monitor and does not emit a result. An event at Run performs the chosen `add`, `subtract`, `multiply`, or `divide` operation and emits the number.

Provide values to both inputs before triggering Run. Sliders emit initial values automatically; text inputs emit when Enter is pressed. Invalid A/B input clears that operand, so a later Run reports a missing value instead of using an older number. Division by zero and non-finite results use Error. Within one graph dispatch, direct A/B deliveries are ordered before Run, including dependent calculations.

The **Price and quantity** template connects two sliders to A and B and a button to Run. The **Number branches** template demonstrates a numeric condition and a separate invalid-input branch.

## Configure the application layout

Click the graph background to open its properties, then choose its **Application layout**:

| Mode | Placement |
| --- | --- |
| Free placement | Uses each visible element's explicit application position and minimum size. |
| Vertical flow | Places root elements in a vertical sequence using their sibling order. |
| Horizontal flow | Places root elements in a horizontal sequence using their sibling order. |

In **Design**, **Move earlier** and **Move later** change sibling order independently of graph positions. Imported format 1–6 projects receive an order matching the older position-based flow layout. Flow modes use natural widget sizing and the space available in the window. They arrange one sequence; use a **Grid** container for multiple columns and nest Rows, Columns, Panels, or Expanders for a richer interface.

The graph canvas describes connections. **Arrange graph (Ctrl+Shift+A)** changes graph positions only; it preserves the application layout. The algorithm places connected blocks by dependency depth and wraps long chains within the canvas. Very large graphs that cannot fit its arrangement bounds remain unchanged with an explanation; split them into smaller workflows. The current arrangement capacity is at most 368 non-overlapping blocks, even though a graph can store more.

**Fit graph (Ctrl+0)** changes the editor view to bring the graph into view. Very large graphs can still exceed the minimum zoom. Use project search or the outline to reach a particular block.

Use **Appearance…** for colors, fonts, borders, wrapping, button styles, and embedded button images. In free placement, width controls wrapping and height is a minimum; natural GTK sizes apply when a dimension is zero. In flow modes, the layout controls sizing and order.

## Find and reuse parts of a project

**Ctrl+F** searches all graphs by graph name, block type, text, movement group, code, dropdown options, and variable binding. Matching is case-insensitive. Multiple query words must all match a result. Select a result to open its graph and focus the matching block. The search window shows up to 250 results; refine a broad query to narrow them down.

**Workflow outline** lists the current graph's blocks, incoming and outgoing connection counts, and whether an event source can reach each block. Select an entry to focus it. Reachability describes connections; it does not predict which values will pass a condition.

To copy several connected blocks, give them the same nonempty **Movement group** name, select a member, and use **Ctrl+C** while the canvas has focus. **Ctrl+X** cuts the same selection. **Ctrl+V** pastes into the current graph, including a different graph in the same editor session.

The copied fragment contains connections between its own blocks and descendants of any selected containers. Connections to blocks outside the fragment are not copied. Cutting removes the selected objects and their incident connections. Pasted groups receive distinct names, so dragging the copy does not move the original group. Stable object IDs and internal action references are remapped for the copy. Undo is available for cuts and pastes. See [component and copy behavior](STUDIO.md#reuse-components) for external action references.

**Ctrl+D** duplicates the selected object or group with its subtree and internal connections. **Duplicate workflow** copies the complete screen, its connections, configuration, bindings, actions, and application layout into another tab. References within the copy receive fresh identities.

## Check a graph before building

**F4** opens static checks for the project. They inspect the graph and configuration without executing blocks or user code.

| Result | Typical cause | Next step |
| --- | --- | --- |
| Error | Unsupported block/configuration, invalid connection, cycle, or invalid range | Select the result and correct the relevant block or connection. |
| Suggestion | Event with no destination, processing block with no input, unreachable branch, unused result, empty code, or a zero divisor | Connect the intended path or change the configuration; an intentional unused branch can remain a design choice. |
| Information | Empty graph, no visible controls, constant Format text, runtime requirement, or overlapping free-placement positions | Decide whether it matches the intended design. |

Static Text labels need no event input. Actions and two-way bindings can provide behavior without graph connections. Checks also report invalid object hierarchies, unsupported actions, missing references, and invalid property bindings. An unreachable graph branch is determined structurally. A design with valid references can still encounter runtime input errors, so also try realistic and invalid values in preview. After editing, use **Check again** to refresh the results.

## Inspect live signals

**F8** opens a preview snapshot and its **Signal monitor**. Interact with the preview as a user would. Each log entry identifies elapsed time, workflow, block number, stage, and a shortened value.

| Stage | Meaning |
| --- | --- |
| `input` | An event source emitted a value, or an asynchronous result resumed processing. |
| `result` | A processing block produced a value. |
| `latched` | Calculate stored a numeric A or B input without running yet. |
| `received` | A destination received a value. |
| `filtered` | A condition stopped this branch. |
| `waiting` | A delayed event was scheduled. |
| `error` | A block could not process the input. |
| `dropped` | A bounded event queue could not accept more work. |

These stage identifiers stay consistent across interface languages. The monitor retains the latest 500 entries. **Pause log** pauses recording while the application continues running; events during the pause are not retained. **Clear** empties the log, without resetting the preview's controls, Counter, or List. Closing the signal monitor also closes its attached preview.

The monitor is useful for an input that disappears at Equals/Contains, a JSON path that does not exist, an invalid number, or a result that reaches the wrong destination. Long displayed values are shortened; the monitor is an inspection aid, not a complete data export.

## Save, export, and upgrade

Save the JSON design before distributing it. Format **7** adds stable screen/object identities, nested layouts, actions, property bindings, and component snapshots to the variable definitions, application-data identity, named connection ports, and existing block settings. Forma 1.3 reads formats **1–6**; older editors cannot read format 7. Keep an original before migrating a project that must still open in an older editor. A manual save retains the immediately previous saved bytes in `.bak`, and later saves replace that backup.

The project's signal language remains independent of the editor language. Existing Russian conditions continue to receive values such as `Да` and `Нет`; user-authored labels, code, and options are retained as written.

Source export includes the current JSON snapshot and a standalone Rust project using the same runtime. Build/Run create an export snapshot automatically. Rust/Cargo, `cc`, `pkg-config`, and GTK/Libadwaita development files are required in the build environment. Python blocks require the selected interpreter's modules. See [INSTALL.md](INSTALL.md) and the editor's environment report if a tool is missing.

Python/Rust code runs with the current user's permissions after the relevant explicit action or consent. Inline execution is limited to ten seconds, Rust compilation to thirty seconds, combined stdout/stderr to 1 MiB, and pending code events to 32 per graph. The full application build is limited to twenty minutes and a 16 MiB log.

The [1.3.0 validation record](RELEASE_1.3.0_VALIDATION.md) records the checks completed for the current release. The [1.2.0 record](RELEASE_1.2.0_VALIDATION.md) remains historical. A successful graph check alone is not a release test result.
