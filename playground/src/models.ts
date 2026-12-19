import * as monaco from "monaco-editor"
import BUILTINS_SQL from "./builtins.sql?raw"

export const builtinsUri = monaco.Uri.parse("file:///builtins.sql")
export const currentUri = monaco.Uri.parse("file:///current.sql")

export function getBuiltinsModel() {
  let builtinsModel = monaco.editor.getModel(builtinsUri)
  if (!builtinsModel) {
    builtinsModel = monaco.editor.createModel(
      BUILTINS_SQL,
      "pgsql",
      builtinsUri,
    )
  }
  return builtinsModel
}

export function getCurrentModel(defaultText?: string | undefined) {
  let currentModel = monaco.editor.getModel(currentUri)
  if (!currentModel) {
    currentModel = monaco.editor.createModel(
      defaultText ?? "",
      "pgsql",
      currentUri,
    )
  }
  return currentModel
}
