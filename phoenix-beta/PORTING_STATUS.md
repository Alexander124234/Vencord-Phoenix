# Vencord → Phoenix port status

## Current coverage

- **33 / 168** Vencord user-plugin folders have a native Phoenix package in this branch.
- **1** additional feature (`showMeYourName`) has an upstream Sunbird-side equivalent, but it is not vendored in this workspace.
- **134** Vencord plugin folders still need native ports.

The two internal Vencord folders, `_api` and `_core`, are framework infrastructure rather than user plugins and are not included in the denominator.

## Native packages included

| Vencord feature folder | Status | Phoenix implementation |
|---|---|---|
| `always-expand-roles` | **Native package included** | [`always-expand-roles`](native-plugins/always-expand-roles/src/lib.rs) |
| `anonymise-file-names` | **Native package included** | [`anonymise-file-names`](native-plugins/anonymise-file-names/src/lib.rs) |
| `bigger-stream-preview` | **Native package included** | [`bigger-stream-preview`](native-plugins/bigger-stream-preview/src/lib.rs) |
| `blur-nsfw` | **Native package included** | [`blur-nsfw`](native-plugins/blur-nsfw/src/lib.rs) |
| `call-timer` | **Native package included** | [`call-timer`](native-plugins/call-timer/src/lib.rs) |
| `clear-urls` | **Native package included** | [`clear-urls`](native-plugins/clear-urls/src/lib.rs) |
| `dearrow` | **Native package included** | [`dearrow`](native-plugins/dearrow/src/lib.rs) |
| `disable-call-idle` | **Native package included** | [`disable-call-idle`](native-plugins/disable-call-idle/src/lib.rs) |
| `game-activity-toggle` | **Native package included** | [`game-activity-toggle`](native-plugins/game-activity-toggle/src/lib.rs) |
| `gif-paste` | **Native package included** | [`gif-paste`](native-plugins/gif-paste/src/lib.rs) |
| `member-count` | **Native package included** | [`member-count`](native-plugins/member-count/src/lib.rs) |
| `message-latency` | **Native package included** | [`message-latency`](native-plugins/message-latency/src/lib.rs) |
| `more-quick-reactions` | **Native package included** | [`more-quick-reactions`](native-plugins/more-quick-reactions/src/lib.rs) |
| `new-guild-settings` | **Native package included** | [`new-guild-settings`](native-plugins/new-guild-settings/src/lib.rs) |
| `no-blocked-messages` | **Native package included** | [`no-blocked-messages`](native-plugins/no-blocked-messages/src/lib.rs) |
| `no-f1` | **Native package included** | [`no-f1`](native-plugins/no-f1/src/lib.rs) |
| `no-pending-count` | **Native package included** | [`no-pending-count`](native-plugins/no-pending-count/src/lib.rs) |
| `no-profile-themes` | **Native package included** | [`no-profile-themes`](native-plugins/no-profile-themes/src/lib.rs) |
| `no-reply-mention` | **Native package included** | [`no-reply-mention`](native-plugins/no-reply-mention/src/lib.rs) |
| `notification-volume` | **Native package included** | [`notification-volume`](native-plugins/notification-volume/src/lib.rs) |
| `reverse-image-search` | **Native package included** | [`reverse-image-search`](native-plugins/reverse-image-search/src/lib.rs) |
| `send-timestamps` | **Native package included** | [`send-timestamps`](native-plugins/send-timestamps/src/lib.rs) |
| `server-list-indicators` | **Native package included** | [`server-list-indicators`](native-plugins/server-list-indicators/src/lib.rs) |
| `show-timeout-duration` | **Native package included** | [`show-timeout-duration`](native-plugins/show-timeout-duration/src/lib.rs) |
| `silent-message-toggle` | **Native package included** | [`silent-message-toggle`](native-plugins/silent-message-toggle/src/lib.rs) |
| `silent-typing` | **Native package included** | [`silent-typing`](native-plugins/silent-typing/src/lib.rs) |
| `text-replace` | **Native package included** | [`text-replace`](native-plugins/text-replace/src/lib.rs) |
| `translate` | **Native package included** | [`translate`](native-plugins/translate/src/lib.rs) |
| `typing-indicator` | **Native package included** | [`typing-indicator`](native-plugins/typing-indicator/src/lib.rs) |
| `unsuppress-embeds` | **Native package included** | [`unsuppress-embeds`](native-plugins/unsuppress-embeds/src/lib.rs) |
| `valid-user` | **Native package included** | [`valid-user`](native-plugins/valid-user/src/lib.rs) |
| `view-icons` | **Native package included** | [`view-icons`](native-plugins/view-icons/src/lib.rs) |
| `view-raw` | **Native package included** | [`view-raw`](native-plugins/view-raw/src/lib.rs) |

## Not ported yet

The following Vencord plugin folders remain in the source tree but do not have a native Phoenix package in this branch:

`accountPanelServerProfile`, `addAttachments`, `alwaysAnimate`, `alwaysTrust`, `arRPC.web`, `autoDndWhilePlaying.discordDesktop`, `betterFolders`, `betterGifAltText`, `betterGifPicker`, `betterRoleContext`, `betterRoleDot`, `betterSearch`, `betterSessions`, `betterSettings`, `betterUploadButton`, `betterYoutubeEmbeds.desktop`, `characterCounter`, `clientTheme`, `colorSighted`, `consoleJanitor`, `consoleShortcuts`, `copyEmojiMarkdown`, `copyFileContents`, `copyUserURLs`, `crashHandler`, `customCommands`, `customIdle`, `customRPC`, `decor`, `devCompanion.dev`, `directFileDownload.desktop`, `dontRoundMyTimestamps`, `editUsers`, `experiments`, `expressionManager`, `f8break`, `fakeNitro`, `fakeProfileThemes`, `favEmojiFirst`, `fixCodeblockGap`, `fixImagesQuality`, `fixSpotifyEmbeds.desktop`, `forceOwnerCrown`, `friendInvites`, `fullSearchContext`, `gifProviderSwitcher`, `greetStickerPicker`, `hideAttachments`, `iLoveSpam`, `ignoreActivities`, `imageFilename`, `imageLink`, `imageZoom`, `implicitRelationships`, `ircColors`, `jumpToTop`, `keepCurrentChannel`, `loadingQuotes`, `mentionAvatars`, `messageClickActions`, `messageLinkEmbeds`, `messageLogger`, `musicRichPresence`, `mutedServersActivityBadge`, `mutualGroupDMs`, `noDeepLinks.web`, `noDevtoolsWarning`, `noMaskedUrlPaste`, `noMiddleClickPaste`, `noMosaic`, `noOnboardingDelay`, `noServerEmojis`, `noSystemBadge.discordDesktop`, `noTypingAnimation`, `noUnblockToJump`, `onePingPerDM`, `oneko`, `openInApp`, `overrideForumDefaults`, `pauseInvitesForever`, `permissionFreeWill`, `permissionsViewer`, `petpet`, `pictureInPicture`, `pinDms`, `plainFolderIcon`, `platformIndicators`, `previewMessage`, `quickMention`, `quickReply`, `reactErrorDecoder`, `readAllNotificationsButton`, `relationshipNotifier`, `replaceGoogleSearch`, `replyTimestamp`, `revealAllSpoilers`, `reviewDB`, `roleColorEverywhere`, `secretRingTone`, `serverInfo`, `shikiCodeblocks.desktop`, `showAllMessageButtons`, `showConnections`, `showHiddenChannels`, `showHiddenThings`, `sortFriendRequests`, `spotifyControls`, `spotifyCrack`, `spotifyShareCommands`, `startupTimings`, `stickerPaste`, `streamerModeOnStream`, `superReactionTweaks`, `themeAttributes`, `typingTweaks`, `unindent`, `unlockedAvatarZoom`, `userMessagesPronouns`, `userVoiceShow`, `usrbg`, `validReply`, `vcDoubleClick`, `vcNarrator`, `vencordToolbox`, `voiceDownload`, `voiceMessages`, `volumeBooster`, `webContextMenus.web`, `webKeybinds.web`, `webPWA.browser`, `webScreenShare.browser`, `webScreenShareFixes.web`, `whoReacted`, `xsOverlay`

## What “port” means here

The packages in `native-plugins/` use Phoenix gateway, request, message, settings, tweak, and UI hooks through the Sunbird SDK. Vencord's old Webpack regular-expression patches, React component patches, Flux-store discovery, Electron main-process hooks, browser-extension APIs, and DOM-dependent code cannot execute unchanged in Phoenix. Those need individual reimplementations against the relevant Phoenix API surface.

The port list is an initial compatibility wave, **not a claim that all of Vencord has been converted**. The QuickJS runtime prototype and the native WASM plugin workspace are separate at this stage. The native modules currently run in a host compatible with the pinned Sunbird SDK; this repository does not yet ship its own Phoenix injector/loader.
