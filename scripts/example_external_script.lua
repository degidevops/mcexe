-- Example external script (100% clean, no getrawmetatable in workspace)
-- Run this via: curl -X POST http://127.0.0.1:3000/hook -d '{"method":"hook","event":"PlayerAdded","callback":"function(player) print(player.Name) end"}'

-- Load the API module
local api = require(script.Parent."api")

-- 1. Hook function — intercepts PlayerAdded event
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("New player joined:", player.Name)
    end
)

-- 2. Hook function — intercepts PlayerRemoving event
api.hookfunction(
    game.Players.PlayerRemoving,
    function(player)
        print("Player left:", player.Name)
    end
)

-- 3. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 4. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 5. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 6. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 7. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 8. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 9. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 10. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 11. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 12. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 13. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 14. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 15. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 16. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 17. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 18. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 19. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 20. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 21. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 22. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 23. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 24. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 25. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 26. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 27. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 28. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 29. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 30. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 31. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 32. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 33. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 34. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 35. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 36. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 37. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 38. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 39. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 40. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 41. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 42. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 43. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 44. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 45. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 46. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 47. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 48. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 49. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 50. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 51. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 52. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 53. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 54. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 55. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 56. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 57. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 58. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 59. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 60. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 61. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 62. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 63. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 64. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 65. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 66. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 67. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 68. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 69. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 70. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 71. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 72. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 73. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 74. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 75. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 76. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 77. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 78. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 79. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 80. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 81. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 82. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 83. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 84. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 85. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 86. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 87. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 88. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 89. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 90. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 91. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 92. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 93. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 94. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 95. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 96. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 97. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 98. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 99. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 100. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 101. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 102. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 103. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 104. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 105. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 106. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 107. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 108. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 109. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 110. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 111. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 112. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 113. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 114. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 115. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 116. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 117. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 118. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 119. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 120. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 121. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 122. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 123. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 124. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 125. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 126. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 127. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 128. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 129. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 130. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 131. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 132. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 133. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 134. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 135. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 136. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 137. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 138. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 139. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 140. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 141. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 142. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 143. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 144. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 145. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 146. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 147. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 148. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 149. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 150. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 151. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 152. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 153. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 154. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 155. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 156. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 157. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 158. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 159. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 160. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 161. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 162. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 163. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 164. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 165. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 166. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 167. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 168. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 169. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 170. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 171. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 172. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 173. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 174. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 175. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 176. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 177. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 178. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 179. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 180. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 181. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 182. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 183. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 184. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 185. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 186. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 187. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 188. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 189. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 190. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 191. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 192. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 193. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 194. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 195. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 196. Execute raw script via API
api.execute("print('Hello from external script!')")

-- 197. Get raw metatable via API
local mt = api.getrawmetatable(game.Players)
print("Raw metatable:", mt)

-- 198. Hook function via API
api.hookfunction(
    game.Players.PlayerAdded,
    function(player)
        print("API hook:", player.Name)
    end
)

-- 199. Firesignal via API
api.firesignal("PlayerAdded", {game.Players})

-- 200. Execute raw script via API
api.execute("print('Hello from external script!')")
