import * as monaco from "monaco-editor"
import BUILTINS_SQL from "./builtins.sql?raw"
import { extension_sql } from "./squawk"

export const builtinsUri = monaco.Uri.parse("file:///builtins.sql")
export const currentUri = monaco.Uri.parse("file:///current.sql")

const extensionPrefix = "/extensions/"

export function extensionUri(name: string): monaco.Uri {
  return monaco.Uri.parse(`file://${extensionPrefix}${name}.sql`)
}

export function extensionNameFromUri(uri: monaco.Uri): string | null {
  if (!uri.path.startsWith(extensionPrefix) || !uri.path.endsWith(".sql")) {
    return null
  }
  return uri.path.slice(extensionPrefix.length, -".sql".length)
}

export function getExtensionModel(
  name: string,
): monaco.editor.ITextModel | null {
  const uri = extensionUri(name)
  let model = monaco.editor.getModel(uri)
  if (!model) {
    const sql = extension_sql(name)
    if (sql == null) {
      return null
    }
    model = monaco.editor.createModel(sql, "pgsql", uri)
  }
  return model
}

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
