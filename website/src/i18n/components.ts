import type { Component } from "../lib/gallery";
import type { Locale } from "./locales";

interface ComponentText {
	title: string;
	about: string;
}

/** Component names and descriptions; English ones come from the gallery itself. */
const translations: Record<Exclude<Locale, "en">, Record<string, ComponentText>> = {
	zh: {
		color: { title: "Color 颜色", about: "主题的颜色变量" },
		type: { title: "Typography 文字排版", about: "文字样式和字体" },
		icons: { title: "Icons 图标", about: "内置图标集" },
		button: { title: "Button 按钮", about: "执行一个操作" },
		menu: { title: "Menu 菜单", about: "按钮下拉菜单、右键菜单和菜单栏" },
		toolbar: { title: "Toolbar 工具栏", about: "标题和相关操作" },
		kbd: { title: "Keyboard 快捷键", about: "以键帽样式显示快捷键" },
		"text-field": { title: "Text field 输入框", about: "输入单行文字" },
		"text-area": { title: "Text area 多行输入框", about: "输入多行文字，也可用作消息编辑框" },
		"number-field": { title: "Number field 数字输入框", about: "输入限定范围内的数字" },
		checkbox: { title: "Checkbox 复选框", about: "选中、未选中或部分选中" },
		switch: { title: "Switch 开关", about: "打开或关闭一项设置" },
		segmented: { title: "Segmented 分段控件", about: "从少量选项中选一个" },
		select: { title: "Select 选择器", about: "从较多选项中选一个" },
		slider: { title: "Slider 滑块", about: "拖动选取数值" },
		"color-well": { title: "Color well 取色器", about: "选取颜色" },
		form: { title: "Form 表单", about: "带标签、说明和错误提示的表单行" },
		table: { title: "Table 表格", about: "可排序，只绘制滚动到可见范围的行" },
		grid: { title: "Data grid 数据表格", about: "十万行的电子表格" },
		tree: { title: "Tree 树", about: "可筛选的层级列表" },
		json: { title: "JSON tree JSON 树", about: "可折叠的 JSON 数据" },
		listbox: { title: "Listbox 列表框", about: "支持搜索和键盘操作的列表" },
		avatar: { title: "Avatar 头像", about: "表示用户或工作区" },
		badge: { title: "Badge and chip 徽标与标签", about: "显示计数、标签和状态色" },
		meter: { title: "Meter 计量条", about: "显示占总量的比例" },
		"card-stack": { title: "Card stack 卡片堆叠", about: "带前后层次的一组卡片" },
		tabs: { title: "Tabs 标签页", about: "在多个视图之间切换" },
		breadcrumbs: { title: "Breadcrumbs 面包屑", about: "显示当前位置的路径" },
		pager: { title: "Pager 分页", about: "在多页内容之间翻页" },
		nav: { title: "Navigation list 导航列表", about: "侧边栏的分组和条目" },
		split: { title: "Split 分栏", about: "可拖动分隔条的窗格" },
		dialog: { title: "Dialog 对话框", about: "继续之前先让用户填写或确认" },
		popover: { title: "Popover 弹出层", about: "贴着控件显示的内容" },
		toast: { title: "Toast 轻提示", about: "短暂显示的通知" },
		empty: { title: "Empty state 空状态", about: "没有内容、加载中或加载失败" },
		status: { title: "Status 状态", about: "状态圆点和状态栏" },
	},
};

export function componentText(locale: Locale, component: Component): ComponentText {
	if (locale === "en") return component;
	const text = translations[locale][component.id];
	if (!text) throw new Error(`src/i18n/components.ts: no ${locale} text for "${component.id}"`);
	return text;
}
