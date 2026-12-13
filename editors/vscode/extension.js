const { LanguageClient } = require('vscode-languageclient/node');

const vscode = require('vscode');
const fs = require('node:fs/promises');
const path = require('node:path');
const os = require('node:os');
const run = require('node:util').promisify(require('node:child_process').execFile);

async function preview() {
  const doc = vscode.window.activeTextEditor?.document;
  if (!vscode.workspace.isTrusted || doc?.languageId !== 'k7-tape' || doc.uri.scheme !== 'file' || doc.isDirty) {
    return vscode.window.showWarningMessage('Open a saved tape in a trusted workspace first.');
  }
  const file = doc.fileName;
  if (await vscode.window.showWarningMessage(
    'Run shell commands and included scripts from ' + file + '?', { modal: true }, 'Run') !== 'Run') return;
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'k7-preview-'));
  try {
    const output = path.join(dir, 'preview.svg');
    await run('k7', [file, '-o', output], { cwd: path.dirname(file) });
    const data = await fs.readFile(output, 'base64');
    const panel = vscode.window.createWebviewPanel('k7.preview', path.basename(file), vscode.ViewColumn.Beside, { localResourceRoots: [] });
    panel.webview.html = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:"><img width="100%" alt="Tape preview" src="data:image/svg+xml;base64,${data}">`;
  } catch (error) {
    vscode.window.showErrorMessage(error.message);
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
}

let client;
exports.activate = async context => {
  context.subscriptions.push(vscode.commands.registerCommand('k7.preview', preview));
  client = new LanguageClient('k7-tape', 'k7 Tape',
    { command: 'k7', args: ['lsp'] },
    { documentSelector: [{ scheme: 'file', language: 'k7-tape' }] });
  await client.start();
};
exports.deactivate = () => client?.stop();
