# Forma 1.3 Studio guide

> **AI assistance disclosure:** Forma's code, documentation, and release materials were written with the help of artificial intelligence (AI).

Forma is a visual studio for building native Linux applications with GTK4. Its interface designer, object tree, event rules, typed data, reusable components, and signal graph edit the same project. You can build a useful application with the built-in tools; Python and inline Rust remain optional ways to extend its behavior.

[README](../README.md) · [Русское руководство](STUDIO.ru.md) · [Installation](INSTALL.md) · [Graph and storage reference](WORKFLOWS.md)

## First launch and repeatable tour

On the first graphical launch, select English or Russian. The editor opens in that language and offers an eight-step tour through Design, the object tree, properties, Logic, Data, Components, Resources and the preview button. Back and Next move between highlights; Skip ends the tour. The preview step explains F5 without running the project or its custom code.

Automatic onboarding is consumed before the welcome window is shown. It never reopens automatically after skipping, closing, interruption or a later update. Existing profiles bypass it. The only manual replay entry is **Settings → Start tour**. Ending the tour restores the previous workspace and leaves the project, data, selection and undo history intact.

`--help`, `--version` and `--doctor` do not consume the first graphical launch. `--language` and `FORMA_LANG` seed the initial choice; a choice made in the welcome screen applies immediately and is saved. On later launches, explicit command-line or environment language choices retain their normal priority. Changing the interface language never translates an opened project's captions, code or signal values.

## Try the complete Studio project

The **Studio project** example brings the workspaces together in one application. Its Dashboard and Settings screens include nested layouts, a persistent task list, a profile name, a daily target, notes, navigation buttons, property bindings, and a reusable action row.

1. Choose **Studio project** in the new-project gallery.
2. In **Design**, select a heading, input, button, or container. The object tree and inspector follow the same selection.
3. Inspect the nesting in the object tree. Change a caption, move an object earlier or later, or choose another **Parent container**.
4. Open a button's **Events and actions** to see its effect. Open an input's **Data bindings** to see which variable it edits.
5. Press **F5** for a running preview. Add a task, change the profile in Settings, and return to Dashboard. Close and reopen the preview to check persistent values.
6. Use **Components** to insert a copy of the saved Preferences actions row and edit that copy independently.
7. Save the project before relying on its persistent data across editor sessions.

The preview takes a snapshot of the design when it opens. Reopen it after changing the project to try the updated interface or behavior.

## Workspaces

| Workspace | Purpose |
| --- | --- |
| **Design** | Arrange the current screen, select objects on the surface or in the tree, change nesting, and inspect properties. |
| **Logic** | Connect event values to transformations, conditions, data operations, code blocks, and visible outputs. |
| **Data** | Define shared application variables, choose initial values and persistence, and find objects that use them. |
| **Components** | Save, insert, update, and remove reusable design snapshots. |
| **Resources** | Review embedded images and optional code resources in the project. |

An object has a stable identity behind its visible name. Renaming it, moving it between containers, changing its sibling order, or rearranging the graph preserves its action references. Object names help organize the project; the **Text** setting controls the caption or placeholder that application users see.

Undo and redo apply to design changes, including hierarchy changes, event rules, bindings, and component operations. A runtime action that changes application data is a separate operation from editing the design.

## Build a nested interface

Choose a root **Screen layout**: **Free placement**, **Vertical**, or **Horizontal**. Free placement uses each root object's coordinates. Flow layouts use sibling order. Inside a container, that container determines how its children are arranged.

| Container | Child layout |
| --- | --- |
| **Column** | Vertical sequence. |
| **Row** | Horizontal sequence. |
| **Grid** | Rows of cells using the configured number of columns. |
| **Panel** | Titled group with a vertical child layout. |
| **Expander** | Collapsible section with a vertical child layout. Its Value is the expanded state. |

Select a container before adding an element to place the new element inside it. Use **Parent container** to move an existing element. **Move earlier** and **Move later** change its position among siblings without changing graph connections. Drag root objects on the design surface when the screen uses Free placement.

The inspector exposes spacing, padding, grid columns, expansion, size, and appearance. A zero size leaves that dimension to the widget's natural size. Nested layouts can combine a Column for the screen, Rows for action bars, a Grid for fields, and Panels for sections.

Only visual objects can be nested. Logic blocks remain in the graph. A container cannot be placed inside itself or one of its descendants. The project supports up to 32 nested container levels.

Deleting a container deletes its descendants. Connections and action references to deleted objects are removed. Deleting a screen also removes navigation rules pointing to it. Undo restores the previous design.

**Visible** and **Enabled** describe the initial runtime state. Hidden and disabled objects stay selectable in Design so you can edit them. A property binding can replace that initial state when the application loads its variables.

### Design viewports

The Desktop, Tablet, and Phone choices set the design surface to **960 × 640**, **768 × 1024**, and **390 × 844**. Use them to inspect the layout at different widths. Exported applications remain resizable native Linux windows; these choices do not produce Android or iOS packages.

## The expanded element library

Forma 1.3 contains **43 block types**. The previous controls, transformations, storage blocks, named graph ports, and code blocks remain available. Fourteen additions provide the nested interface tools and additional GTK controls:

| Element | Main behavior |
| --- | --- |
| Column, Row, Grid, Panel | Arrange nested children. |
| Expander | Show or collapse a nested section. |
| Image | Display an image embedded in the project. |
| Checkbox | Edit a Boolean value with a labeled checkbox. |
| Number input | Enter a number using Minimum, Maximum, and Step. |
| Password input | Conceal entered text and submit it with Enter. |
| Separator | Visually divide sections. |
| Heading | Display prominent text; signals or a Text binding can update it. |
| Spinner | Display activity while its Boolean Value is true. |
| Link button | Open its configured HTTP or HTTPS address; it also supports Click rules. |
| Text area | Edit multiple lines directly; supports changes while typing and Ctrl+Enter submission. |

**Multiline input** remains a separate control with an explicit **Send** button. **Text area** is useful for notes and other immediately bound text. Password input conceals the widget's contents; project files and application variables do not provide encrypted secret storage.

## Configure behavior with events and actions

Select an object, open **Events and actions**, and choose **Add action**. Each rule specifies an event, an action, a target where needed, and a value source. The dialog validates references and supported operations before saving the rule. Rules run in their listed order.

| Event | Typical use |
| --- | --- |
| **Click** | Button or Link button activation. |
| **Value changes** | An input is edited, a selection changes, or a processing block produces a value. |
| **Submit** | Enter in Text input or Password input, Send in Multiline input, or Ctrl+Enter in Text area. |
| **Screen opens** | Initialize a visible screen when it becomes active, including returning to it through navigation. |

The editor offers only events that the selected object supports. The older **On open** logic block retains its startup behavior: it emits its configured value once when the application starts.

### Available actions

| Action | Target and result |
| --- | --- |
| **Set text** | Change a supported object's caption, label, or input placeholder. |
| **Set value** | Change an input value, selection, progress value, expanded state, or spinner state. |
| **Set visibility** | Show or hide a visual object using a Boolean value. |
| **Set enabled** | Enable or disable a visual object using a Boolean value. |
| **Toggle visibility** | Reverse a visual object's current visibility. |
| **Write variable** | Validate a value against a variable's type and commit it. |
| **Add record** | Append a text record to a List variable containing records. Bound Record list views update. |
| **Clear object** | Empty a text input, text area, ordinary List, or Record list. |
| **Open screen** | Activate another screen in the same application. |
| **Show notification** | Show a message in preview or request a desktop notification in an exported application. |
| **Copy text** | Place the chosen value on the clipboard. |
| **Send signal** | Emit a value from a block's Value output into its graph connections. |

**Set text** and **Set value** serve different properties. For a Text input, Set text changes its placeholder and Set value changes the user's input. To update a displayed result, use Set text on Text or Heading. To clear an input after submitting it, use Clear object.

An action's value can come from the **Event value**, a **Fixed value**, another **Object value**, or an **Application variable**. Object and screen selections use stable identities, so renaming the selected object does not break the rule. Object targets and sources may be on another screen in the same project.

Boolean properties accept `true`/`false`, `Yes`/`No`, or `Да`/`Нет`, ignoring case and surrounding whitespace. Number values must be finite. A Dropdown's value must match one of its configured options.

### Example: add a task and clear the input

1. In Data, create `tasks` as a **List**, use `[]` as its initial value, and enable persistence.
2. Add a Record list and choose `tasks` as its variable.
3. Add a Text input and a Button. Give them useful object names, such as `New task` and `Add task`.
4. On the button, add a **Click → Add record** rule. Select `tasks` as the target, choose **Object value**, and select the Text input as its source.
5. Add a second **Click → Clear object** rule targeting that input.
6. Add equivalent **Submit** rules to the input if Enter should also submit a task.
7. Preview the screen and test both the button and Enter.

Record text must be nonblank and no larger than 4,096 bytes. Record lists keep their existing schema and 1,000-record limit. A failed action reports an error and skips the remaining actions for that event. In this example, a failed Add record therefore keeps the input available for correction.

## Keep properties synchronized with data

Open an object's **Data bindings** to connect supported properties to variables. A binding applies the variable's current value at startup and updates the object after accepted changes. Each property can have one binding.

| Property | Supported objects | Variable type |
| --- | --- | --- |
| **Text** | Button, Text, Notification, text-input captions/placeholders, Panel, Checkbox label, Heading, Expander label, Link button, and multiline/text-area captions. | Any type, displayed as text. |
| **Value** | Text input, Password input, Multiline input, Text area, Dropdown. | Text. |
| **Value** | Slider, Number input, Progress. | Number. |
| **Value** | Switch, Checkbox, Expander, Spinner. | Boolean. |
| **Visible** | All visual objects. | Boolean. |
| **Enabled** | All visual objects. | Boolean. |

Enable **Two-way: save user changes** on an editable Value binding to write user input back to the variable. This is available for text inputs, text areas, Dropdown, Slider, Number input, Switch, Checkbox, and Expander. Progress and Spinner display values; their bindings are one-way. Text, Visible, and Enabled bindings are also one-way.

Two inputs can bind to the same variable on different screens. For example, bind a Settings name field to a persistent Text variable with two-way enabled, and bind a Dashboard heading's Text to that variable. Accepted edits refresh the heading automatically.

Programmatic property updates suppress their corresponding GTK change callbacks. A Set value action on a two-way bound input still writes the variable. This avoids a property update accidentally retriggering its own input event. **Read variable** blocks continue to observe accepted variable changes and can pass them into the signal graph.

Preview data and exported-application data use separate storage namespaces. Saving a project saves variable definitions and initial values; it does not copy current runtime records into an export. See the [storage reference](WORKFLOWS.md#application-variables-and-storage) for paths, limits, and recovery behavior.

## Reuse components

Select a container, element, or named group and choose **Save selected as component**. A snapshot includes the selected objects, nested descendants, internal connections, property bindings, and action rules that can remain self-contained.

In Components, **Insert** creates fresh objects in the selected container or at the screen root. The copy receives new identities, and internal references are remapped to that copy. **Update from selection** replaces the saved snapshot explicitly. Existing copies keep their current design. Removing a component from the library leaves inserted copies in place.

Widget references outside the saved selection are omitted, and an external parent is detached. Variable references and navigation to real project screens remain, so a component can share application data and navigation. Components are local to their project. A component containing nonvisual logic blocks must be inserted at screen level.

Ordinary copy/paste also preserves complete selected subtrees. Within the same screen, valid references to objects outside the copied selection can remain. When pasted into another screen, such external object references are removed; internal references are remapped to the pasted objects.

## Combine actions with the graph

Actions make direct interactions easy to read: click, collect a field value, save it, update a section, or navigate. The Logic graph remains useful for reusable transformations, branches, arithmetic, delays, and optional scripts. Both operate on the same objects and variables.

Use **Send signal** when an action should feed an existing graph. Use **Read variable** to begin a graph whenever shared data changes. An input may have both event rules and graph connections; configure both deliberately to avoid duplicating the same effect.

Graph connections remain acyclic. Actions and variable observers can create indirect feedback, so the runtime shares bounded work queues and event-chain limits across those paths. Debug preview records action and signal activity; a limit error identifies behavior that needs to stop feeding itself.

## Check and export

Use **F4** to inspect problems, **F8** for Debug preview, and **F5** for ordinary preview. Checks include hierarchy validity, supported action targets, missing references, variable types, and duplicate property bindings. Use search to locate object names, captions, variables, and action text.

Save the JSON design, then choose **Export source**, **Build**, or **Build and run**. The generated GTK application uses the shared model and runtime, including nested containers, event actions, bindings, and navigation. Building native code needs the Rust/GTK development toolchain described in [Installation](INSTALL.md). Built-in behavior does not require users to write Python.

Forma 1.3 writes **project format 7** and reads **formats 1–6**. Migration gives screens and objects stable identities and preserves legacy flow order. Earlier editor versions cannot read format 7; retain an original when an older editor must still open the project. The existing manual-save `.bak` behavior remains available.

Projects support up to 128 screens, 128 saved components, and 10,000 objects in total, including component snapshots. Each screen or component is limited to 2,000 objects and 8,000 signal connections. An object can have 64 actions and four property bindings; a project can contain 10,000 actions with up to 16 MiB of action value text. These limits keep saved designs and runtime work bounded.
