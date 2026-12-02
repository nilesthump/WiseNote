export const preferencesEnglish: Record<string, string> = {
  常规: "General",
  "API-KEY": "API-KEY",
  "Base URL": "Base URL",
  数据目录: "Data folder",
  "当前目录：{path}": "Current folder: {path}",
  选择文件夹: "Choose folder",
  应用目录: "Apply folder",
  "请在 Windows 应用中选择文件夹": "Choose a folder in the Windows app.",
  "data_directory 必须为绝对目录路径":
    "The data_directory setting requires an absolute folder path.",
  "无法将数据目录保存为 UTF-8 路径":
    "The data folder path cannot be saved as UTF-8.",
  "{path}：请输入数据目录的绝对路径":
    "{path}: Enter an absolute data folder path.",
  "{path}：目标文件已存在，请选择其他目录":
    "{path}: The destination file exists. Choose another folder.",
  "{path}：目标已被替换，请选择其他目录":
    "{path}: The destination has been replaced. Choose another folder.",
  "{path}：迁移记录格式无效": "{path}: Invalid migration record.",
  "{path}：活动数据库与迁移记录不符":
    "{path}: The active database does not match the migration record.",
  "{path}：迁移副本校验失败，版本 {version}，完整性 {integrity}":
    "{path}: Could not verify the migrated copy. Version: {version}. Integrity: {integrity}.",
  "{error}；清理迁移文件失败：{detail}":
    "{error}. Could not clean up migration files: {detail}",
  "配置文件缺失：{path}": "Missing settings file: {path}",
  "{path} 第 {line} 行：{detail}": "{path}, line {line}: {detail}",
  "保存配置失败：{error}；恢复配置副本失败：{detail}":
    "Could not save settings: {error}. Could not restore the backup: {detail}",
  界面语言: "Interface language",
  "导入本地语言包（JSON）": "Import local language pack (JSON)",
  "语言包不是有效的 JSON 文件": "The language pack is not valid JSON.",
  "语言包已导入，可在界面语言中选择。":
    "Language pack installed. Select it under Interface language.",
  模型名称: "Model name",
  模型配置: "Model profiles",
  "配置名称（可选）": "Profile name (optional)",
  "API key（可选）": "API key (optional)",
  留空以自动发现模型: "Leave blank for model discovery",
  新增配置: "Add profile",
  编辑配置: "Edit profile",
  删除配置: "Delete profile",
  保存配置: "Save profile",
  请先选择或新增模型配置: "Select or add a model profile first.",
  "无法读取已保存的密钥，请新增替代配置":
    "The saved key cannot be read. Add a replacement profile.",
  "正在读取模型设置…": "Loading model settings…",
  模型设置格式无效: "Invalid model settings.",
  "无法读取已保存的密钥，请重新填写":
    "The saved key could not be read. Enter it again.",
  "可填写 HTTP(S) 根地址、版本或代理前缀，也可粘贴完整的 /chat/completions 地址。保存后显示 API 前缀。":
    "Enter an HTTP(S) root URL, a version or proxy prefix, or a full /chat/completions URL. The field shows the API prefix after saving.",
  "请输入 HTTP 或 HTTPS 地址，移除凭据、查询参数及片段":
    "Enter an HTTP or HTTPS URL. Remove credentials, query parameters and fragments.",
  "模型端点或模型不存在，请检查地址和模型名称":
    "Endpoint or model not found. Check the URL and model name.",
  "模型端点拒绝认证，请检查 API key 和模型权限":
    "Authentication failed. Check your API key and model permissions.",
  "端点未返回唯一可用模型，请在 API-KEY 设置中填写模型名称":
    "Model discovery requires exactly one available model. Enter a model name in API-KEY settings.",
  "获取模型列表失败，请填写模型名称。{detail}":
    "Could not retrieve the model list. Enter a model name. {detail}",
  "{detail}（HTTP {status}）": "{detail} (HTTP {status})",
  模型端点的上下文或输出限额不足:
    "The endpoint's context or output limit is too low.",
  "模型端点拒绝参数，请检查模型名称、上下文和输出上限":
    "The endpoint rejected the parameters. Check the model name, context and output limit.",
  模型端点请求超时: "The model request timed out.",
  "模型端点连接或传输失败，请检查地址和网络":
    "The model connection or transfer failed. Check the URL and network.",
  "模型端点限流或配额不足，请稍后重试":
    "The endpoint rate limit or quota was reached. Try again later.",
  "模型端点要求重定向，请填写最终地址":
    "The endpoint requested a redirect. Enter the final URL.",
  模型端点返回错误: "The model endpoint returned an error.",
  模型端点响应体过大: "The model response was too large.",
  "模型端点返回了无效 JSON": "The model endpoint returned invalid JSON.",
  请先填写模型地址: "Enter a model endpoint first.",
  "密钥不能包含空白、控制字符或非 ASCII 字符":
    "The key must contain printable ASCII characters without spaces.",
  未知的模型设置字段: "Unknown model setting.",
  "密钥需要在 Windows 账户中读取与保存":
    "Use a Windows account to read and save the API key.",
  密钥数据过长: "The API key is too long.",
  "无法使用当前 Windows 账户保护密钥":
    "The current Windows account could not encrypt the API key.",
  "无法使用当前 Windows 账户读取密钥，请重新填写":
    "The current Windows account could not read the key. Enter it again.",
  "工作国家／地区": "Work country / region",
  日程时区: "Schedule time zone",
  "中国 · 北京": "China · Beijing",
  "日本 · 东京": "Japan · Tokyo",
  "美国 · 纽约": "United States · New York",
  "美国 · 芝加哥": "United States · Chicago",
  "美国 · 丹佛": "United States · Denver",
  "美国 · 凤凰城": "United States · Phoenix",
  "美国 · 洛杉矶": "United States · Los Angeles",
  "美国 · 安克雷奇": "United States · Anchorage",
  "美国 · 檀香山": "United States · Honolulu",
  中国: "China",
  美国: "United States",
  日本: "Japan",
  国家日历: "National calendar",
  普通工作日: "Regular weekday",
  普通周末: "Weekend",
  法定休假: "Public holiday",
  调休工作日: "Designated workday",
  工作日: "Workday",
  假日: "Holiday",
  "日期分类未知，可手工标记。":
    "Calendar data is unavailable for this date. You can set its status below.",
  日期标记: "Day override",
  按国家日历: "Use national calendar",
  设为工作日: "Set as workday",
  设为假日: "Set as holiday",
  待公布或缺失: "Calendar unavailable",
  休: "Off",
  班: "Work",
  未知: "?",
  设置文件格式无效: "Invalid settings file format.",
  常规设置格式无效: "Invalid general preferences.",
  不支持该工作地区: "Unsupported work region.",
  "请选择支持的工作国家／地区": "Choose a supported work country or region.",
  "日期范围须为连续的 1 至 366 天": "Choose 1 to 366 consecutive days.",
  "请选择工作日、假日或恢复国家日历":
    "Choose workday, holiday, or the national calendar.",
  找不到该语言包: "Language pack not found.",
  "语言包需要语言标识、名称和非空译文":
    "A language pack needs a locale, name and nonempty translations.",
  内置语言不能被覆盖: "Built-in languages cannot be replaced.",
};
