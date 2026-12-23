// Runs before index.html in the Windows app and gives the page its native side (src/main.rs).
// index.html checks for window.DesktopBridge, as it does for AndroidBridge on Android.
(() => {
  'use strict';
  if (window.top !== window || window.DesktopBridge) return;
  const call = (cmd, args, options) => window.__TAURI__.core.invoke(cmd, args, options);
  // a picture goes over as raw bytes, its other arguments as headers
  const send = async (cmd, blob, args) => call(cmd, new Uint8Array(await blob.arrayBuffer()),
    { headers: Object.fromEntries(Object.entries(args).map(([k, v]) => [k, encodeURIComponent(v)])) });
  const TYPES = { jpg: 'image/jpeg', jpeg: 'image/jpeg', jfif: 'image/jpeg', png: 'image/png', webp: 'image/webp',
                  bmp: 'image/bmp', gif: 'image/gif', avif: 'image/avif', ico: 'image/x-icon' };
  function unpack(buf) {              // see files::pack
    const b = new Uint8Array(buf);
    if (!b.length) return null;
    const n = new DataView(b.buffer, b.byteOffset).getUint32(0, true);
    const name = new TextDecoder().decode(b.subarray(4, 4 + n));
    return new File([b.subarray(4 + n)], name, { type: TYPES[name.split('.').pop().toLowerCase()] || '' });
  }
  window.DesktopBridge = {
    version: '__VERSION__',
    pickSave: (name, folder, pngOnly) => call('pick_save', { name, folder, pngOnly }),
    pickFolder: () => call('pick_folder'),
    canReplace: path => call('can_replace', { path }),
    writeImage: (blob, path) => send('write_image', blob, { path }),
    writeInto: (blob, folder, name) => send('write_into', blob, { folder, name }),
    async copyFiles(files) {
      await call('copy_begin');
      for (const f of files) await send('copy_add', f, { name: f.name });
      await call('copy_end');
    },
    clipboardFile: async () => unpack(await call('clipboard_file')),
    nextOpened: async () => unpack(await call('next_opened')),
    confirm: (message, yes) => call('confirm', { message, yes }),
    setTitle: name => call('set_title', { name }),
    openUrl: url => call('open_url', { url }),
    openWhatsApp: () => call('open_whatsapp'),
    quit: () => call('quit'),
  };
})();
