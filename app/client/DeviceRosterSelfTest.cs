// SPDX-License-Identifier: GPL-2.0-only
namespace NekoDrop;

/// <summary>
/// --device-roster-selftest: the radar must never merge two senders by name
/// when their address is known, and an ask that arrives before its peer must
/// be claimed by the peer row instead of leaving two rows behind.
/// </summary>
internal static class DeviceRosterSelfTest
{
    internal static int Run()
    {
        try
        {
            CheckAskBeforePeerClaimedByAddress();
            CheckSameNamePeersStayApart();
            CheckLegacyNameFallback();
            CheckAmbiguousNameDoesNotMerge();
            CheckAmbiguousNameIsNotAdopted();
            CheckPeerIdForOtherProtocols();
            CheckXiaomiProtocol();
            CheckAddressSpelling();
            CheckPluginDeviceKindsAndRoster();
            Console.WriteLine("device roster self-test: ok");
            return 0;
        }
        catch (Exception e)
        {
            Console.Error.WriteLine("FAIL " + e.Message);
            return 1;
        }
    }

    static void Check(bool ok, string message)
    {
        if (!ok) throw new InvalidOperationException(message);
    }

    static Device Peer(string id, string name, string protocol = "airdrop", string? address = null) => new()
    {
        Id = id,
        Address = address ?? (protocol == "airdrop" ? id : ""),
        Name = name,
        Model = "iPhone",
        Protocol = protocol,
    };

    static Request Ask(string id, string sender, string? peerId = null, string? address = null) => new()
    {
        Id = id,
        Sender = sender,
        Model = "iPhone",
        What = "1 file",
        PeerId = peerId,
        PeerAddress = address,
    };

    /// <summary>The 06:01 log: ask first, then mDNS gives the peer. One row must remain.</summary>
    static void CheckAskBeforePeerClaimedByAddress()
    {
        const string mine = "fe80::807e:34ff:fe56:c1c9", other = "fe80::1111:2222:3333:4444";
        var devices = new List<Device>();
        var request = Ask("r1", "doubao-iPhobos", mine, mine);
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && devices[0].ForAsk, "an ask without a known peer must get a placeholder");

        // Another iPhone with the same name shows up first: it must not take the ask.
        var sameName = Peer(other, "doubao-iPhobos");
        devices.Add(sameName);
        DeviceRoster.Adopt(devices, sameName);
        Check(devices.Count == 2 && sameName.Ask is null && request.PeerAddress == mine,
              "a same-named peer adopted someone else's ask");

        var sender = Peer(mine, "doubao-iPhobos");
        devices.Add(sender);
        DeviceRoster.Adopt(devices, sender);
        Check(devices.Count == 2 && ReferenceEquals(sender.Ask, request) && devices.All(d => !d.ForAsk),
              "the ask-before-peer placeholder was not claimed by its address");
    }

    static void CheckSameNamePeersStayApart()
    {
        const string one = "fe80::1", two = "fe80::2";
        var devices = new List<Device> { Peer(one, "doubao-iPhobos"), Peer(two, "doubao-iPhobos") };
        var request = Ask("r2", "doubao-iPhobos", two, two);
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 2 && devices[0].Ask is null && ReferenceEquals(devices[1].Ask, request),
              "an ask went to the first device with the sender's name, not its address");
    }

    static void CheckLegacyNameFallback()
    {
        var devices = new List<Device> { Peer("fe80::3", "doubao-iPhobos") };
        var request = Ask("r3", "doubao-iPhobos");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && ReferenceEquals(devices[0].Ask, request),
              "an engine without addresses lost its single-device name match");
    }

    static void CheckAmbiguousNameDoesNotMerge()
    {
        var devices = new List<Device> { Peer("fe80::4", "doubao-iPhobos"), Peer("fe80::5", "doubao-iPhobos") };
        var request = Ask("r4", "doubao-iPhobos");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 3 && devices[^1].ForAsk && devices[0].Ask is null && devices[1].Ask is null,
              "a name with two matching devices was guessed instead of using a placeholder");
    }

    static void CheckAmbiguousNameIsNotAdopted()
    {
        var first = Peer("fe80::6", "doubao-iPhobos");
        var second = Peer("fe80::7", "doubao-iPhobos");
        var devices = new List<Device> { first, second };
        var request = Ask("r6", "doubao-iPhobos");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 3 && devices[^1].ForAsk, "a two-name tie did not get a placeholder");
        DeviceRoster.Adopt(devices, first);
        Check(devices.Count == 3 && first.Ask is null && devices[^1].ForAsk,
              "a name-only request was guessed onto one of two matching devices");
    }

    static void CheckPeerIdForOtherProtocols()
    {
        var devices = new List<Device>();
        var request = Ask("lsr:abc", "Android", "ls:fingerprint");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && devices[0].ForAsk && devices[0].Protocol == "localsend",
              "a LocalSend request was not held for its peer id");

        var peer = Peer("ls:fingerprint", "Android", "localsend");
        devices.Add(peer);
        DeviceRoster.Adopt(devices, peer);
        Check(devices.Count == 1 && ReferenceEquals(peer.Ask, request),
              "the LocalSend peer id did not claim its pending request");
    }

    static void CheckAddressSpelling()
    {
        var devices = new List<Device> { Peer("fe80::807e:34ff:fe56:c1c9", "doubao-iPhobos") };
        var request = Ask("r5", "doubao-iPhobos", "FE80::807E:34FF:FE56:C1C9%2", "FE80::807E:34FF:FE56:C1C9%2");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && ReferenceEquals(devices[0].Ask, request),
              "the same IPv6 address in another spelling did not match");
    }

    static void CheckXiaomiProtocol()
    {
        var devices = new List<Device>();
        var request = Ask("mx:abc", "Xiaomi phone", address: "192.0.2.25");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && devices[0].ForAsk && devices[0].Protocol == XiaomiShareEngine.Protocol &&
              ReferenceEquals(devices[0].Ask, request) && Relay.ProtocolOf("mx:abc") == RelayEnd.Xiaomi,
              "a Xiaomi Share request was not put on a Xiaomi protocol row");

        devices.Clear();
        request = Ask("xlyra:abc", "Native Xiaomi phone", address: "192.0.2.26");
        DeviceRoster.Attach(devices, request);
        Check(devices.Count == 1 && devices[0].ForAsk && devices[0].Protocol == XiaomiShareEngine.Protocol &&
              ReferenceEquals(devices[0].Ask, request) && Relay.ProtocolOf("xlyra:abc") == RelayEnd.Xiaomi,
              "a native Xiaomi Lyra request was not put on a Xiaomi protocol row");
        var lyraPeer = Peer("mlx:192.0.2.26:5000", "Native Xiaomi phone", XiaomiLyraShareEngine.ProtocolName, "192.0.2.26");
        devices.Add(lyraPeer);
        DeviceRoster.Adopt(devices, lyraPeer);
        Check(devices.Count == 1 && ReferenceEquals(lyraPeer.Ask, request) && !lyraPeer.ForAsk,
              "a discovered xiaomi-lyra peer did not adopt its pending xlyra request");

        var mac = new Device { Id = "m", Name = "PC", Model = "MacBookPro18,3" };
        var phone = new Device { Id = "p", Name = "Phone", Model = "LocalSend · Xiaomi" };
        foreach (var model in new[] { "LocalSend · Windows", "LocalSend · Computer" })
        {
            var pc = new Device { Id = "w", Name = "PC", Model = model };
            Check(pc.DeviceKind == "desktop" && pc.Glyph == mac.Glyph, "a LocalSend PC does not have a computer icon");
        }
        Check(phone.DeviceKind == "phone" && phone.Glyph != mac.Glyph, "a LocalSend phone lost its phone icon");
    }

    static void CheckPluginDeviceKindsAndRoster()
    {
        foreach (var model in new[]
        {
            "NAS · Linux", "NAS · Windows", "WebDAV · OpenList", "SFTP · fnOS",
            "Synology DSM", "QNAP QTS", "Nextcloud Files",
        })
        {
            var nas = new Device { Id = "nas:1", Name = "Target", Model = model };
            Check(nas.DeviceKind == "server" && nas.Glyph == "\uE753",
                  $"NAS/server model '{model}' expected server/E753, got {nas.DeviceKind}/{nas.Glyph}");
        }

        foreach (var model in new[]
        {
            "Push · Windows", "Push · Linux", "Push · Broadcast", "Push · Telegram",
            "Push · Bark", "Push · ntfy", "Feishu Bot", "Lark Webhook",
            "Discord", "Slack", "DingTalk", "Custom Webhook",
        })
        {
            var push = new Device { Id = "push:1", Name = "Channel", Model = model };
            Check(push.DeviceKind == "service" && push.Glyph == "\uE8BD",
                  $"Push/service model '{model}' expected service/E8BD, got {push.DeviceKind}/{push.Glyph}");
        }

        var tdMac = new Device { Id = "td:mac", Name = "studio", Model = "Taildrop · macOS" };
        Check(tdMac.DeviceKind == "laptop" && tdMac.Glyph == "\uE7F8", "Taildrop · macOS gets laptop glyph");

        var tdWin = new Device { Id = "td:win", Name = "workstation", Model = "Taildrop · Windows" };
        var tdLinux = new Device { Id = "td:lin", Name = "serverbox", Model = "Taildrop · Linux" };
        Check(tdWin.DeviceKind == "desktop" && tdWin.Glyph == "\uE7F8", "Taildrop · Windows gets desktop glyph");
        Check(tdLinux.DeviceKind == "desktop" && tdLinux.Glyph == "\uE7F8", "Taildrop · Linux gets desktop glyph");

        var tdIos = new Device { Id = "td:ios", Name = "iPhone", Model = "Taildrop · iOS" };
        Check(tdIos.DeviceKind == "phone" && tdIos.Glyph == "\uE8EA", "Taildrop · iOS gets phone glyph");

        // Incoming Taildrop ask with empty peer id uses placeholder cleanly, while matching PeerId adopts.
        var devices = new List<Device>();
        var anonAsk = Ask("pluginreq:io.github.zheznanohana.taildrop:r1", "Taildrop", peerId: null);
        DeviceRoster.Attach(devices, anonAsk);
        Check(devices.Count == 1 && devices[0].ForAsk && devices[0].Protocol == "plugin:io.github.zheznanohana.taildrop",
              "plugin ask without peer id creates placeholder under plugin protocol");

        devices.Clear();
        var peer = Peer("plugin:io.github.zheznanohana.taildrop:n1", "MacBook", "plugin:io.github.zheznanohana.taildrop", address: "");
        devices.Add(peer);
        var matchedAsk = Ask("pluginreq:io.github.zheznanohana.taildrop:r2", "MacBook", peerId: "plugin:io.github.zheznanohana.taildrop:n1");
        DeviceRoster.Attach(devices, matchedAsk);
        Check(devices.Count == 1 && ReferenceEquals(peer.Ask, matchedAsk),
              "plugin ask with matching peer id attaches to discovered peer");
    }
}
