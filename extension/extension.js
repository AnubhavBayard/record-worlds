/* Shows the picture that the Rust program record-worlds draws, above the notifications in the
 * clock dropdown. The program does the rest; the lines they exchange are listed in its main.rs.
 *
 * Off: gnome-extensions disable record-worlds@local
 */
const { Clutter, Cogl, Gio, GLib } = imports.gi;
const Main = imports.ui.main;

const PROGRAM = GLib.build_filenamev([GLib.get_user_data_dir(), 'record-worlds', 'target', 'release', 'record-worlds']);
const PICTURE = GLib.build_filenamev([GLib.get_user_runtime_dir(), 'record-worlds.rgba']);

let program, toProgram, stopped, picture, menu, menuSignal;

function send(line) {
    try {
        toProgram.write_all(`${line}\n`, null);
    } catch (e) {
        logError(e, 'record-worlds');
    }
}

function windowTitles() {
    return global.get_window_actors()
        .map(actor => (actor.meta_window.get_title() ?? '').replace(/\s+/g, ' '))
        .join('\t');
}

function listen(lines) {
    let bytes, width, height;
    const image = new Clutter.Image();
    const handle = {
        size: (w, h) => {
            [width, height] = [Number(w), Number(h)];
            bytes = GLib.MappedFile.new(PICTURE, false).get_bytes();
            picture.set({ width, height, content: image });
        },
        titles: () => send(`titles ${windowTitles()}`),
        show: () => picture.show(),
        hide: () => picture.hide(),
        frame: half => {
            const size = width * height * 4;
            image.set_bytes(bytes.new_from_bytes(half * size, size),
                Cogl.PixelFormat.RGBA_8888_PRE, width, height, width * 4);
        },
    };
    const next = () => lines.read_line_async(GLib.PRIORITY_DEFAULT, stopped, (_, result) => {
        try {
            const [line] = lines.read_line_finish_utf8(result);
            if (line === null) {
                picture.hide();
                return;
            }
            const [word, ...rest] = line.split(' ');
            handle[word](...rest);
            next();
        } catch (e) {
            if (!e.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED)) {
                logError(e, 'record-worlds');
                picture?.hide();
            }
        }
    });
    next();
}

function init() {}

function enable() {
    const { _messageList: list, menu: dateMenu } = Main.panel.statusArea.dateMenu;
    program = Gio.Subprocess.new([PROGRAM, PICTURE],
        Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE);
    toProgram = program.get_stdin_pipe();
    stopped = new Gio.Cancellable();

    // The right margin lines it up with the music card below.
    picture = new Clutter.Actor({ visible: false, x_align: Clutter.ActorAlign.CENTER, margin_right: 11, margin_bottom: 8 });
    list._scrollView.get_parent().insert_child_at_index(picture, 0);
    menu = dateMenu;
    menuSignal = menu.connect('open-state-changed', (_, open) => send(open ? 'open' : 'closed'));
    listen(new Gio.DataInputStream({ base_stream: program.get_stdout_pipe() }));
}

function disable() {
    menu.disconnect(menuSignal);
    stopped.cancel();
    program.force_exit();
    picture.destroy();
    program = toProgram = stopped = picture = menu = null;
}
