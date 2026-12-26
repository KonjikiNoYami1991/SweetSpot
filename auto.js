// Runs in every frame of the sites the user allowed: asks whether this tab should start by itself.
chrome.runtime.sendMessage({ to: 'background', cmd: 'hello' }).catch(() => {});
