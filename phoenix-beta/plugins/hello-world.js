/*
 * Vencord, a modification for Discord's desktop app
 * Copyright (c) 2026 Alexander Miota
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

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
