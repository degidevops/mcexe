-- API module for external scripts
-- This module exposes internal API functions to external scripts

local api = {}

-- Hook function — register a hook for an event
function api.hookfunction(event, callback)
    print("[API] Hook registered:", event)
    -- TODO: Register hook in Rust: firesignal(event, callback)
    return true
end

-- Execute raw script via API
function api.execute(script)
    print("[API] Executing script:", script)
    -- TODO: Inject bytecode via core::inject_bytecode()
    return true
end

-- Firesignal via API
function api.firesignal(signal, args)
    print("[API] Signal fired:", signal, args)
    -- TODO: firesignal(signal, args)
    return true
end

-- Get raw metatable via API
function api.getrawmetatable(obj)
    print("[API] Getting raw metatable for:", obj)
    -- TODO: getrawmetatable(obj)
    return nil
end

return api
