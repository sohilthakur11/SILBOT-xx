let wasm;

const cachedTextDecoder = (typeof TextDecoder !== 'undefined' ? new TextDecoder('utf-8', { ignoreBOM: true, fatal: true }) : { decode: () => { throw Error('TextDecoder not available') } } );

if (typeof TextDecoder !== 'undefined') { cachedTextDecoder.decode(); };

let cachedUint8ArrayMemory0 = null;

function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}
/**
 * Presets as JSON: [{"name":..,"description":..}, ...]
 * @returns {string}
 */
export function planar_presets() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.planar_presets();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

let cachedUint32ArrayMemory0 = null;

function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.byteLength === 0) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let cachedFloat32ArrayMemory0 = null;

function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let WASM_VECTOR_LEN = 0;

const cachedTextEncoder = (typeof TextEncoder !== 'undefined' ? new TextEncoder('utf-8') : { encode: () => { throw Error('TextEncoder not available') } } );

const encodeString = (typeof cachedTextEncoder.encodeInto === 'function'
    ? function (arg, view) {
    return cachedTextEncoder.encodeInto(arg, view);
}
    : function (arg, view) {
    const buf = cachedTextEncoder.encode(arg);
    view.set(buf);
    return {
        read: arg.length,
        written: buf.length
    };
});

function passStringToWasm0(arg, malloc, realloc) {

    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }

    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = encodeString(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

let cachedInt32ArrayMemory0 = null;

function getInt32ArrayMemory0() {
    if (cachedInt32ArrayMemory0 === null || cachedInt32ArrayMemory0.byteLength === 0) {
        cachedInt32ArrayMemory0 = new Int32Array(wasm.memory.buffer);
    }
    return cachedInt32ArrayMemory0;
}

function getArrayI32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getInt32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_export_0.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

const PlanarEngineFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_planarengine_free(ptr >>> 0, 1));

export class PlanarEngine {

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PlanarEngineFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_planarengine_free(ptr, 0);
    }
    /**
     * @returns {Int32Array}
     */
    hole_nodes() {
        const ret = wasm.planarengine_hole_nodes(this.__wbg_ptr);
        var v1 = getArrayI32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Int32Array}
     */
    semi_nodes() {
        const ret = wasm.planarengine_semi_nodes(this.__wbg_ptr);
        var v1 = getArrayI32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Current particle nodes as ASCII art (paste back in as a configuration).
     * @returns {string}
     */
    initial_art() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.planarengine_initial_art(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {boolean}
     */
    is_finished() {
        const ret = wasm.planarengine_is_finished(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} q
     * @param {number} r
     * @returns {number}
     */
    particle_at(q, r) {
        const ret = wasm.planarengine_particle_at(this.__wbg_ptr, q, r);
        return ret;
    }
    /**
     * @returns {string}
     */
    status_json() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.planarengine_status_json(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Everything particle `i` senses and decides, for the inspector.
     * @param {number} i
     * @returns {string}
     */
    inspect_json(i) {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.planarengine_inspect_json(this.__wbg_ptr, i);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {Int32Array}
     */
    initial_nodes() {
        const ret = wasm.planarengine_initial_nodes(this.__wbg_ptr);
        var v1 = getArrayI32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    particle_count() {
        const ret = wasm.planarengine_particle_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {string}
     */
    last_event_json() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.planarengine_last_event_json(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The most recently ended round: its moves and the configuration when it
     * ended ("null" before the first round ends).
     * @returns {string}
     */
    last_round_json() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.planarengine_last_round_json(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * spec: preset | random:N,H,SEED | ASCII art | "q,r q,r ...".
     * algo: chle|lesc · sched: async|seq · walls: occupied|contracted ·
     * contract: any-empty|in-only · delay: async Act deferral (0 = none).
     * @param {string} spec_text
     * @param {string} algo
     * @param {string} sched
     * @param {number} seed
     * @param {string} walls
     * @param {string} contract
     * @param {number} delay
     */
    constructor(spec_text, algo, sched, seed, walls, contract, delay) {
        const ptr0 = passStringToWasm0(spec_text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(algo, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(sched, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ptr3 = passStringToWasm0(walls, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len3 = WASM_VECTOR_LEN;
        const ptr4 = passStringToWasm0(contract, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len4 = WASM_VECTOR_LEN;
        const ret = wasm.planarengine_new(ptr0, len0, ptr1, len1, ptr2, len2, seed, ptr3, len3, ptr4, len4, delay);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0] >>> 0;
        PlanarEngineFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Replay: rebuild from the start and advance to event index `target`.
     * Runs are deterministic from the seed, so this reproduces the same history.
     * @param {number} target
     */
    seek(target) {
        wasm.planarengine_seek(this.__wbg_ptr, target);
    }
    /**
     * One scheduler event (a Look or an Act). False once finished.
     * @returns {boolean}
     */
    step() {
        const ret = wasm.planarengine_step(this.__wbg_ptr);
        return ret !== 0;
    }
    reset() {
        wasm.planarengine_reset(this.__wbg_ptr);
    }
    /**
     * @returns {number}
     */
    events() {
        const ret = wasm.planarengine_events(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    rounds() {
        const ret = wasm.planarengine_rounds(this.__wbg_ptr);
        return ret;
    }
    /**
     * Per particle: [q, r, expDir|-1, pendingKind (0 none, 1 expand, 2 contract), pendingDir|-1].
     * @returns {Int32Array}
     */
    snapshot() {
        const ret = wasm.planarengine_snapshot(this.__wbg_ptr);
        var v1 = getArrayI32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Up to `n` events; returns how many happened.
     * @param {number} n
     * @returns {number}
     */
    step_many(n) {
        const ret = wasm.planarengine_step_many(this.__wbg_ptr, n);
        return ret >>> 0;
    }
}

const SilbotEngineFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_silbotengine_free(ptr >>> 0, 1));

export class SilbotEngine {

    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SilbotEngineFinalization.unregister(this);
        return ptr;
    }

    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_silbotengine_free(ptr, 0);
    }
    /**
     * @returns {Uint32Array}
     */
    active_ids() {
        const ret = wasm.silbotengine_active_ids(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * New log lines, joined by '\n' (empty string if none).
     * @returns {string}
     */
    drain_logs() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.silbotengine_drain_logs(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * The last completed round: [round number, particles that expanded in
     * it, particles that contracted in it, expanded particles at its end,
     * contracted particles at its end].
     * @returns {Uint32Array}
     */
    last_round() {
        const ret = wasm.silbotengine_last_round(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    wall_color() {
        const ret = wasm.silbotengine_wall_color(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} id
     * @returns {number}
     */
    agent_color(id) {
        const ret = wasm.silbotengine_agent_color(this.__wbg_ptr, id);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    agent_count() {
        const ret = wasm.silbotengine_agent_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    block_depth() {
        const ret = wasm.silbotengine_block_depth(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    block_width() {
        const ret = wasm.silbotengine_block_width(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    block_height() {
        const ret = wasm.silbotengine_block_height(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    funnel_count() {
        const ret = wasm.silbotengine_funnel_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Number of completed rounds. A round lasts as long as one expansion or
     * contraction, so every particle can act once in it.
     * @returns {number}
     */
    round_number() {
        const ret = wasm.silbotengine_round_number(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * State counts ordered as contracted, expanding, waiting,
     * finishing expansion, contracting, and solidified.
     * @returns {Uint32Array}
     */
    state_counts() {
        const ret = wasm.silbotengine_state_counts(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Ids of agents created since the last call (create a mesh for each).
     * @returns {Uint32Array}
     */
    drain_spawned() {
        const ret = wasm.silbotengine_drain_spawned(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {boolean} on
     */
    set_auto_fill(on) {
        wasm.silbotengine_set_auto_fill(this.__wbg_ptr, on);
    }
    /**
     * @returns {number}
     */
    sphere_radius() {
        const ret = wasm.silbotengine_sphere_radius(this.__wbg_ptr);
        return ret;
    }
    remove_funnels() {
        wasm.silbotengine_remove_funnels(this.__wbg_ptr);
    }
    /**
     * One agent's transform: [px,py,pz, qx,qy,qz,qw, sx,sy,sz].
     * @param {number} id
     * @returns {Float32Array}
     */
    agent_transform(id) {
        const ret = wasm.silbotengine_agent_transform(this.__wbg_ptr, id);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {boolean}
     */
    is_auto_filling() {
        const ret = wasm.silbotengine_is_auto_filling(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {number}
     */
    structure_count() {
        const ret = wasm.silbotengine_structure_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {boolean} dark
     * @returns {number}
     */
    background_color(dark) {
        const ret = wasm.silbotengine_background_color(this.__wbg_ptr, dark);
        return ret >>> 0;
    }
    /**
     * Ids of agents that turned solid since the last call.
     * @returns {Uint32Array}
     */
    drain_solidified() {
        const ret = wasm.silbotengine_drain_solidified(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    solidified_count() {
        const ret = wasm.silbotengine_solidified_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * 0xRRGGBB colour per node, same order as positions.
     * @returns {Uint32Array}
     */
    structure_colors() {
        const ret = wasm.silbotengine_structure_colors(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * 10 floats per active agent, same order as `active_ids()`.
     * @returns {Float32Array}
     */
    active_transforms() {
        const ret = wasm.silbotengine_active_transforms(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * World positions, 3 floats per node, in InstancedMesh instance order.
     * @returns {Float32Array}
     */
    structure_positions() {
        const ret = wasm.silbotengine_structure_positions(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {boolean}
     */
    is_simulation_complete() {
        const ret = wasm.silbotengine_is_simulation_complete(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Returns the funnel's world position [x, y, z], or an empty array if
     * the node is not on top or the column already has a funnel.
     * @param {number} index
     * @returns {Float32Array}
     */
    place_funnel_at_structure_node(index) {
        const ret = wasm.silbotengine_place_funnel_at_structure_node(this.__wbg_ptr, index);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * `size`: "big" or "small". `seed`: any number (e.g. from Math.random()).
     * @param {string} size
     * @param {number} seed
     */
    constructor(size, seed) {
        const ptr0 = passStringToWasm0(size, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.silbotengine_new(ptr0, len0, seed);
        this.__wbg_ptr = ret >>> 0;
        SilbotEngineFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} dt
     */
    update(dt) {
        wasm.silbotengine_update(this.__wbg_ptr, dt);
    }
    /**
     * @param {number} speed
     */
    set_speed(speed) {
        wasm.silbotengine_set_speed(this.__wbg_ptr, speed);
    }
    /**
     * @returns {string}
     */
    size_name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.silbotengine_size_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);

            } catch (e) {
                if (module.headers.get('Content-Type') != 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else {
                    throw e;
                }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);

    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };

        } else {
            return instance;
        }
    }
}

function __wbg_get_imports() {
    const imports = {};
    imports.wbg = {};
    imports.wbg.__wbindgen_init_externref_table = function() {
        const table = wasm.__wbindgen_export_0;
        const offset = table.grow(4);
        table.set(0, undefined);
        table.set(offset + 0, undefined);
        table.set(offset + 1, null);
        table.set(offset + 2, true);
        table.set(offset + 3, false);
        ;
    };
    imports.wbg.__wbindgen_string_new = function(arg0, arg1) {
        const ret = getStringFromWasm0(arg0, arg1);
        return ret;
    };
    imports.wbg.__wbindgen_throw = function(arg0, arg1) {
        throw new Error(getStringFromWasm0(arg0, arg1));
    };

    return imports;
}

function __wbg_init_memory(imports, memory) {

}

function __wbg_finalize_init(instance, module) {
    wasm = instance.exports;
    __wbg_init.__wbindgen_wasm_module = module;
    cachedFloat32ArrayMemory0 = null;
    cachedInt32ArrayMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;


    wasm.__wbindgen_start();
    return wasm;
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (typeof module !== 'undefined') {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();

    __wbg_init_memory(imports);

    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }

    const instance = new WebAssembly.Instance(module, imports);

    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (typeof module_or_path !== 'undefined') {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (typeof module_or_path === 'undefined') {
        module_or_path = new URL('silbot_core_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    __wbg_init_memory(imports);

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync };
export default __wbg_init;
