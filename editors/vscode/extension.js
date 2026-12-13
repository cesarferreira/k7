const { LanguageClient } = require('vscode-languageclient/node');

let client;
exports.activate = async () => {
  client = new LanguageClient('k7-tape', 'k7 Tape',
    { command: 'k7', args: ['lsp'] },
    { documentSelector: [{ scheme: 'file', language: 'k7-tape' }] });
  await client.start();
};
exports.deactivate = () => client?.stop();
