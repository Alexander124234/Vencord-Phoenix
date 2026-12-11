// @name Hello World
// @description Confirms that the Rust-hosted QuickJS runtime can start a plugin.
// @version 0.1.0
// @author Vencord Phoenix

VencordPhoenix.registerPlugin({
    name: "Hello World",

    start(api) {
        api.log.info("Hello from a JavaScript plugin hosted by Rust.");
    },

    stop(api) {
        api.log.info("Hello World stopped.");
    }
});
