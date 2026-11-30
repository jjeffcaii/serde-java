package com.example;

import java.io.Serializable;

public class NumberDemo implements Serializable {

  private static final long serialVersionUID = -436687903444382902L;

  private Byte byteValue;
  private Short shortValue;
  private Integer intValue;
  private Long longValue;
  private Float floatValue;
  private Double doubleValue;

  public Byte getByteValue() {
	return byteValue;
  }

  public void setByteValue(Byte byteValue) {
	this.byteValue = byteValue;
  }

  public Short getShortValue() {
	return shortValue;
  }

  public void setShortValue(Short shortValue) {
	this.shortValue = shortValue;
  }

  public Integer getIntValue() {
	return intValue;
  }

  public void setIntValue(Integer intValue) {
	this.intValue = intValue;
  }

  public Long getLongValue() {
	return longValue;
  }

  public void setLongValue(Long longValue) {
	this.longValue = longValue;
  }

  public Float getFloatValue() {
	return floatValue;
  }

  public void setFloatValue(Float floatValue) {
	this.floatValue = floatValue;
  }

  public Double getDoubleValue() {
	return doubleValue;
  }

  public void setDoubleValue(Double doubleValue) {
	this.doubleValue = doubleValue;
  }
}
